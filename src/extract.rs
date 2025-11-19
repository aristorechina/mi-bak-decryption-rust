//! 备份文件解包与解压

use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use anyhow::{anyhow, Result};
use flate2::read::GzDecoder;
use indicatif::ProgressBar;
use aes::Aes256;
use cipher::{BlockDecrypt, generic_array::GenericArray, KeyInit};
use block_padding::Pkcs7;
use tar::Archive;

use crate::constants;
use crate::utils::{
    build_password_key, create_progress_bar, ensure_directory_exists, get_file_size,
    hex_to_bytes, make_key_checksum, read_header_line, sanitize_filename_in_path,
};

struct DecryptReader<R: Read> {
    inner: R,
    cipher: Aes256,
    prev: [u8; 16],
    stash: Vec<u8>,
    out_buf: Vec<u8>,
    finished: bool,
}

impl<R: Read> DecryptReader<R> {
    fn new(inner: R, key: &[u8], iv: &[u8]) -> Result<Self> {
        let cipher = Aes256::new(GenericArray::from_slice(key));
        let mut prev = [0u8; 16];
        prev.copy_from_slice(iv);
        Ok(Self { inner, cipher, prev, stash: Vec::new(), out_buf: Vec::new(), finished: false })
    }
}

impl<R: Read> Read for DecryptReader<R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.finished && self.out_buf.is_empty() { return Ok(0); }
        if !self.out_buf.is_empty() {
            let n = out.len().min(self.out_buf.len());
            out[..n].copy_from_slice(&self.out_buf[..n]);
            self.out_buf.drain(0..n);
            return Ok(n);
        }
        let mut tmp = [0u8; 64 * 1024];
        let n = self.inner.read(&mut tmp)?;
        if n > 0 {
            self.stash.extend_from_slice(&tmp[..n]);
            while self.stash.len() >= 32 {
                let block = &self.stash[..16];
                let mut pt = GenericArray::clone_from_slice(block);
                self.cipher.decrypt_block(&mut pt);
                for i in 0..16 { pt[i] ^= self.prev[i]; }
                self.prev.copy_from_slice(block);
                self.out_buf.extend_from_slice(&pt);
                self.stash.drain(0..16);
                if self.out_buf.len() >= out.len() { break; }
            }
        } else {
            if self.stash.len() < 16 { return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "ciphertext too short")); }
            // process all remaining blocks, handle PKCS7 on the last block
            while self.stash.len() > 16 {
                let block = &self.stash[..16];
                let mut pt = GenericArray::clone_from_slice(block);
                self.cipher.decrypt_block(&mut pt);
                for i in 0..16 { pt[i] ^= self.prev[i]; }
                self.prev.copy_from_slice(block);
                self.out_buf.extend_from_slice(&pt);
                self.stash.drain(0..16);
            }
            let last = &mut GenericArray::clone_from_slice(&self.stash[..16]);
            self.cipher.decrypt_block(last);
            let mut last_bytes = last.to_vec();
            for i in 0..16 { last_bytes[i] ^= self.prev[i]; }
            // remove padding
            let pad_len = *last_bytes.last().unwrap() as usize;
            if pad_len == 0 || pad_len > 16 { return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid padding")); }
            let content_len = 16 - pad_len;
            self.out_buf.extend_from_slice(&last_bytes[..content_len]);
            self.stash.clear();
            self.finished = true;
        }
        let n = out.len().min(self.out_buf.len());
        out[..n].copy_from_slice(&self.out_buf[..n]);
        self.out_buf.drain(0..n);
        Ok(n)
    }
}

pub fn extract_android_backup(
    backup_file: impl AsRef<Path>,
    output_dir: impl AsRef<Path>,
    password: Option<&str>,
    keep_tar: bool,
) -> Result<()> {
    ensure_directory_exists(&output_dir)?;
    let temp_tar = backup_file
        .as_ref()
        .with_file_name(format!("{}.tar", backup_file.as_ref().file_stem().unwrap().to_string_lossy()));
    unpack_backup(&backup_file, &temp_tar, password)?;
    extract_tar_with_progress(&temp_tar, &output_dir)?;
    if !keep_tar { let _ = std::fs::remove_file(&temp_tar); }
    Ok(())
}

pub fn unpack_backup(
    backup_file: impl AsRef<Path>,
    tar_file: impl AsRef<Path>,
    password: Option<&str>,
) -> Result<()> {
    let mut file = File::open(&backup_file)?;
    let magic = read_header_line(&mut file)?;
    if magic.trim() != constants::BACKUP_FILE_HEADER_MAGIC { return Err(anyhow!("无效的备份文件头: {}", magic)); }
    let version: u32 = read_header_line(&mut file)?.parse()?;
    if !(constants::BACKUP_FILE_V1..=constants::BACKUP_FILE_V5).contains(&version) {
        return Err(anyhow!("不支持的备份文件版本: {}", version));
    }
    let compressed = read_header_line(&mut file)? == "1";
    let encryption_alg = read_header_line(&mut file)?;
    let is_encrypted = encryption_alg == constants::ENCRYPTION_ALGORITHM_NAME;

    // 继续读取，进入数据部分

    let mut data_reader: Box<dyn Read> = if is_encrypted {
        let pw = password.ok_or_else(|| anyhow!("备份文件已加密，但未提供密码"))?;
        let user_salt = hex_to_bytes(&read_header_line(&mut file)?)?;
        let ck_salt = hex_to_bytes(&read_header_line(&mut file)?)?;
        let rounds: u32 = read_header_line(&mut file)?.parse()?;
        let user_iv = hex_to_bytes(&read_header_line(&mut file)?)?;
        let mk_blob = hex_to_bytes(&read_header_line(&mut file)?)?;
        // 解密 master key blob（一次性解密并解析）
        let cipher = Aes256::new(GenericArray::from_slice(&build_password_key(pw, &user_salt, rounds, true)));
        let mut out = mk_blob.clone();
        // 简化：由于 blob 长度通常较小，这里一次性处理并使用 PKCS7 去填充
        // CBC: 需要先解密再 XOR 前一块
        if out.len() % 16 != 0 { return Err(anyhow!("主密钥数据长度无效")); }
        let mut prev = user_iv.clone();
        let mut plain = Vec::with_capacity(out.len());
        for chunk in out.chunks_exact(16) {
            let mut block = GenericArray::clone_from_slice(chunk);
            cipher.decrypt_block(&mut block);
            for i in 0..16 { block[i] ^= prev[i]; }
            plain.extend_from_slice(&block);
            prev.copy_from_slice(chunk);
        }
        let pad = *plain.last().ok_or_else(|| anyhow!("主密钥数据为空"))? as usize;
        if pad == 0 || pad > 16 { return Err(anyhow!("主密钥数据填充无效")); }
        plain.truncate(plain.len() - pad);

        let mut off = 0usize;
        let iv_len = plain[off] as usize; off += 1;
        let iv = plain[off..off + iv_len].to_vec(); off += iv_len;
        let mk_len = plain[off] as usize; off += 1;
        let mk = plain[off..off + mk_len].to_vec(); off += mk_len;
        let checksum_len = plain[off] as usize; off += 1;
        let mk_checksum = plain[off..off + checksum_len].to_vec();

        let calc_ck = make_key_checksum(&mk, &ck_salt, rounds, true);
        let valid = calc_ck == mk_checksum || make_key_checksum(&mk, &ck_salt, rounds, false) == mk_checksum;
        if !valid { return Err(anyhow!("主密钥校验失败，密码可能不正确")); }

        let dec_reader = DecryptReader::new(file, &mk, &iv)?;
        Box::new(dec_reader) as Box<dyn Read>
    } else {
        Box::new(file) as Box<dyn Read>
    };

    if compressed {
        data_reader = Box::new(GzDecoder::new(data_reader));
    }

    let total = get_file_size(&backup_file)?;
    let pb = create_progress_bar("解包进度", total);
    let mut processed: u64 = 0;

    let mut tar_out = File::create(&tar_file)?;
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = data_reader.read(&mut buf)?;
        if n == 0 { break; }
        tar_out.write_all(&buf[..n])?;
        processed += n as u64;
        pb.set_position(processed.min(total));
    }
    pb.finish();
    Ok(())
}

pub fn extract_tar_with_progress(tar_file: impl AsRef<Path>, output_dir: impl AsRef<Path>) -> Result<()> {
    let tar_size = get_file_size(&tar_file)?;
    let pb = create_progress_bar("解压进度", tar_size);
    let file = File::open(&tar_file)?;
    let mut archive = Archive::new(file);
    let mut bytes = 0u64;
    for entry in archive.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.to_path_buf();
        let mut out_path = PathBuf::from(output_dir.as_ref());
        out_path.push(sanitize_filename_in_path(&path));
        if let Some(parent) = out_path.parent() { ensure_directory_exists(parent)?; }
        entry.unpack(&out_path)?;
        bytes += entry.size();
        pb.set_position(bytes.min(tar_size));
    }
    pb.finish();
    Ok(())
}
//! 工具函数

use std::fs;
use std::io::{Read};
use std::path::{Path, PathBuf};

use anyhow::{anyhow, Result};
use indicatif::{ProgressBar, ProgressStyle};
use pbkdf2::pbkdf2_hmac;
use sha1::Sha1;

pub fn get_file_size(path: impl AsRef<Path>) -> Result<u64> {
    let meta = fs::metadata(path)?;
    Ok(meta.len())
}

pub fn create_progress_bar(title: &str, total: u64) -> ProgressBar {
    let pb = ProgressBar::new(total);
    pb.set_message(title.to_string());
    pb.set_style(ProgressStyle::with_template("{msg} [{bar}] {percent}% | ETA: {eta} | {bytes}/{total_bytes}").unwrap().progress_chars("█░"));
    pb
}

pub fn read_header_line<R: Read>(reader: &mut R) -> Result<String> {
    let mut buf = Vec::new();
    let mut byte = [0u8; 1];
    loop {
        match reader.read(&mut byte)? {
            0 => break,
            _ => {
                if byte[0] == b'\n' { break; }
                buf.push(byte[0]);
            }
        }
    }
    if buf.is_empty() { return Err(anyhow!("流结束，未找到换行符")); }
    Ok(String::from_utf8(buf)?)
}

pub fn hex_to_bytes(s: &str) -> Result<Vec<u8>> {
    Ok(hex::decode(s)?)
}

pub fn password_to_bytes(password: &str, use_utf8: bool) -> Vec<u8> {
    if use_utf8 { password.as_bytes().to_vec() } else { password.bytes().collect() }
}

pub fn build_password_key(password: &str, salt: &[u8], rounds: u32, use_utf8: bool) -> Vec<u8> {
    let mut out = vec![0u8; crate::constants::PBKDF2_KEY_SIZE];
    let pw = password_to_bytes(password, use_utf8);
    pbkdf2_hmac::<Sha1>(&pw, salt, rounds, &mut out);
    out
}

pub fn make_key_checksum(key: &[u8], salt: &[u8], rounds: u32, _use_utf8: bool) -> Vec<u8> {
    let mut out = vec![0u8; crate::constants::PBKDF2_KEY_SIZE];
    pbkdf2_hmac::<Sha1>(key, salt, rounds, &mut out);
    out
}

pub fn ensure_directory_exists(path: impl AsRef<Path>) -> Result<()> {
    let p = path.as_ref();
    if !p.exists() { fs::create_dir_all(p)?; }
    Ok(())
}

pub fn sanitize_filename_in_path(path: &Path) -> PathBuf {
    let comps: Vec<_> = path.components().collect();
    let mut parts: Vec<String> = Vec::new();
    for c in comps {
        let s = c.as_os_str().to_string_lossy().to_string();
        parts.push(s);
    }
    if let Some(last) = parts.last_mut() {
        *last = last.replace(":", "_").replace("*", "_").replace("?", "_")
            .replace("\"", "_").replace("<", "_").replace(">", "_").replace("|", "_");
    }
    parts.iter().collect()
}
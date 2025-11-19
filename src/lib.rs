//! 小米备份文件解密工具 - Rust 库入口
//!
//! 提供与原项目等价的 API：
//! - `decrypt_bak_file`
//! - `extract_android_backup`
//! - `unpack_backup`
//! - `extract_tar_with_progress`
//! - `process_backup_file`
//!
//! # 示例
//! ```no_run
//! use mi_bak::process_backup_file;
//! process_backup_file("backup.bak", "./out", Some("mypassword"), false).unwrap();
//! ```

pub mod constants;
pub mod decrypt;
pub mod extract;
pub mod utils;

use std::path::Path;

use anyhow::Result;

pub use decrypt::decrypt_bak_file;
pub use extract::{extract_android_backup, extract_tar_with_progress, unpack_backup};

pub fn process_backup_file(
    input_file_path: impl AsRef<Path>,
    output_dir: impl AsRef<Path>,
    password: Option<&str>,
    keep_temp: bool,
) -> Result<()> {
    use std::fs;
    use std::path::PathBuf;

    let p = input_file_path.as_ref();
    let stem = p.file_stem().unwrap().to_string_lossy();
    let ext = p.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let mut decrypted = PathBuf::from(p.parent().unwrap_or_else(|| Path::new(".")));
    decrypted.push(format!("{}_decrypted{}", stem, ext));

    decrypt_bak_file(&input_file_path, &decrypted)?;
    extract_android_backup(&decrypted, &output_dir, password, keep_temp)?;
    if !keep_temp && decrypted.exists() { let _ = fs::remove_file(decrypted); }
    Ok(())
}

pub fn process_backup_directory(
    input_dir: impl AsRef<Path>,
    output_dir: Option<&Path>,
    password: Option<&str>,
    keep_temp: bool,
    recursive: bool,
) -> Result<()> {
    use std::fs;
    use std::path::PathBuf;

    let mut stack: Vec<PathBuf> = vec![input_dir.as_ref().to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                if recursive { stack.push(path); }
                continue;
            }
            let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
            let lower = name.to_ascii_lowercase();
            if !(lower.ends_with(".bak") || lower.ends_with(".ab")) { continue; }

            let base_out = if let Some(o) = output_dir { PathBuf::from(o) } else { dir.clone() };
            let stem = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
            let out_dir = base_out.join(format!("{}_processed", stem));
            if !out_dir.exists() { fs::create_dir_all(&out_dir)?; }

            // 判断是否已是 .ab：读取头部前几字节
            let is_ab = {
                use std::io::Read;
                let mut f = fs::File::open(&path)?;
                let mut buf = [0u8; 16];
                let n = f.read(&mut buf)?;
                n >= 8 && std::str::from_utf8(&buf[..n]).unwrap_or("").starts_with(crate::constants::BACKUP_FILE_HEADER_MAGIC)
            };

            if is_ab {
                extract_android_backup(&path, &out_dir, password, keep_temp)?;
            } else {
                let mut decrypted = PathBuf::from(path.parent().unwrap_or(Path::new(".")));
                let stem = path.file_stem().unwrap().to_string_lossy();
                let ext = path.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
                decrypted.push(format!("{}_decrypted{}", stem, ext));
                decrypt_bak_file(&path, &decrypted)?;
                extract_android_backup(&decrypted, &out_dir, password, keep_temp)?;
                if !keep_temp && decrypted.exists() { let _ = fs::remove_file(decrypted); }
            }
        }
    }
    Ok(())
}
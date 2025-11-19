//! 备份文件前置加密数据移除

use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use anyhow::Result;

use crate::utils::{create_progress_bar, get_file_size};

pub fn decrypt_bak_file(input: impl AsRef<Path>, output: impl AsRef<Path>) -> Result<()> {
    let mut in_file = File::open(&input)?;
    let mut out_file = File::create(&output)?;
    let total = get_file_size(&input)?;
    let pb = create_progress_bar("解密进度", total);

    let mut found = false;
    let mut buf = Vec::new();
    let mut processed: u64 = 0;
    let mut chunk = [0u8; 64 * 1024];
    loop {
        let n = in_file.read(&mut chunk)?;
        if n == 0 { break; }
        processed += n as u64;
        pb.set_position(processed.min(total));
        if found {
            out_file.write_all(&chunk[..n])?;
            continue;
        }
        buf.extend_from_slice(&chunk[..n]);
        let mut idx = None;
        for i in 0..buf.len().saturating_sub(1) {
            if buf[i] == 0x41 && buf[i + 1] == 0x4E { idx = Some(i); break; }
        }
        if let Some(i) = idx {
            found = true;
            out_file.write_all(&buf[i..])?;
            buf.clear();
        } else if buf.len() > 1 {
            let last = buf[buf.len() - 1];
            buf.clear();
            buf.push(last);
        }
    }
    if !found && !buf.is_empty() { out_file.write_all(&buf)?; }
    pb.finish();
    Ok(())
}
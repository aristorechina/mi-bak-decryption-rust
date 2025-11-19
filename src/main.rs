use std::path::PathBuf;

use clap::{Parser, Subcommand};
use mi_bak::{decrypt_bak_file, extract_android_backup};

#[derive(Parser)]
#[command(name = "mi-bak", about = "小米备份文件解密和解压工具", version = "2.3.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Decrypt { input: PathBuf, output: Option<PathBuf>, #[arg(short, long)] force: bool },
    Extract { input: PathBuf, output: Option<PathBuf>, #[arg(short, long)] password: Option<String>, #[arg(short, long)] force: bool, #[arg(short = 'k', long = "keep-tar")] keep_tar: bool },
    Process { input: PathBuf, output: Option<PathBuf>, #[arg(short, long)] password: Option<String>, #[arg(short, long)] force: bool, #[arg(short = 'k', long = "keep-temp")] keep_temp: bool },
    Batch { input_dir: PathBuf, output_dir: Option<PathBuf>, #[arg(short, long)] password: Option<String>, #[arg(short, long)] recursive: bool, #[arg(short = 'k', long = "keep-temp")] keep_temp: bool },
}

fn main() {
    let cli = Cli::parse();
    let res = match cli.command {
        Commands::Decrypt { input, mut output, force } => {
            if output.is_none() {
                let stem = input.file_stem().unwrap().to_string_lossy().to_string();
                let ext = input.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
                output = Some(input.parent().unwrap_or_else(|| input.as_path()).join(format!("{}_decrypted{}", stem, ext)));
            }
            if let Some(ref out) = output {
                if out.exists() && !force { eprintln!("输出文件已存在，使用 --force 覆盖"); std::process::exit(1); }
            }
            decrypt_bak_file(&input, &output.unwrap())
        }
        Commands::Extract { input, mut output, password, force, keep_tar } => {
            if output.is_none() {
                let stem = input.file_stem().unwrap().to_string_lossy().to_string();
                output = Some(input.parent().unwrap_or_else(|| input.as_path()).join(format!("{}_extracted", stem)));
            }
            if let Some(ref out) = output {
                if out.exists() && !force { eprintln!("输出目录已存在，使用 --force 覆盖"); std::process::exit(1); }
            }
            extract_android_backup(&input, &output.unwrap(), password.as_deref(), keep_tar)
        }
        Commands::Process { input, mut output, password, force, keep_temp } => {
            if output.is_none() {
                let stem = input.file_stem().unwrap().to_string_lossy().to_string();
                output = Some(input.parent().unwrap_or_else(|| input.as_path()).join(format!("{}_processed", stem)));
            }
            if let Some(ref out) = output {
                if out.exists() && !force { eprintln!("输出目录已存在，使用 --force 覆盖"); std::process::exit(1); }
            }
            mi_bak::process_backup_file(&input, &output.unwrap(), password.as_deref(), keep_temp)
        }
        Commands::Batch { input_dir, output_dir, password, recursive, keep_temp } => {
            mi_bak::process_backup_directory(&input_dir, output_dir.as_deref(), password.as_deref(), keep_temp, recursive)
        }
    };
    if let Err(e) = res {
        eprintln!("错误: {}", e);
        std::process::exit(1);
    }
}
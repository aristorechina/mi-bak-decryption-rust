//! 常量定义

pub const BACKUP_FILE_HEADER_MAGIC: &str = "ANDROID BACKUP";
pub const BACKUP_FILE_V1: u32 = 1;
pub const BACKUP_FILE_V2: u32 = 2;
pub const BACKUP_FILE_V3: u32 = 3;
pub const BACKUP_FILE_V4: u32 = 4;
pub const BACKUP_FILE_V5: u32 = 5;
pub const ENCRYPTION_ALGORITHM_NAME: &str = "AES-256";
pub const ENCRYPTION_MECHANISM: &str = "aes-256-cbc";
pub const PBKDF2_HASH_ALGORITHM: &str = "sha1";
pub const PBKDF2_KEY_SIZE: usize = 32;
pub const PBKDF2_DEFAULT_ITERATIONS: u32 = 10000;
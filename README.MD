# 小米备份文件解密工具

这是一个用于处理小米备份文件(.bak)的命令行工具，可以移除文件开头的加密数据并解压安卓备份文件。

**本项目为 [NNNNzs/mi-bak-decryption](https://github.com/NNNNzs/mi-bak-decryption) 的 Rust 重构版**

作者: Aristore

## 安装与运行

- 直接下载并运行 release 的二进制（Windows）
- 从源码构建（Rust 1.76+）：
  - 在项目根目录执行 `cargo build --release`
  - 运行：`target/release/mi-bak <command>`

## 使用方法

### 解密备份文件

将小米备份文件(.bak)解密，移除文件开头的加密数据：

```bash
mi-bak decrypt <输入文件路径> [输出文件路径] [选项]
```

选项：
- `-f, --force` - 如果输出文件已存在，强制覆盖

示例：
```bash
mi-bak decrypt backup.bak                    # 解密到默认输出文件
mi-bak decrypt backup.bak output.ab          # 解密到指定文件
mi-bak decrypt backup.bak output.ab --force  # 强制覆盖已存在的文件
```

### 解压备份文件

将解密后的备份文件解压到指定目录：

```bash
mi-bak extract <备份文件路径> [输出目录] [选项]
```

选项：
- `-p, --password <password>` - 备份文件密码（如果有）
- `-f, --force` - 如果输出目录已存在，强制覆盖
- `-k, --keep-tar` - 保留临时TAR文件

示例：
```bash
mi-bak extract backup.ab                     # 解压到默认目录
mi-bak extract backup.ab ./extracted_files   # 解压到指定目录
mi-bak extract backup.ab -p mypassword       # 使用密码解压加密备份
mi-bak extract backup.ab -k                  # 保留临时TAR文件
```

### 一键解密并解压

一步完成解密和解压操作：

```bash
mi-bak process <输入文件路径> [输出目录] [选项]
```

选项：
- `-p, --password <password>` - 备份文件密码（如果有）
- `-f, --force` - 如果输出文件/目录已存在，强制覆盖
- `-k, --keep-temp` - 保留临时文件（解密后的文件和TAR文件）

示例：
```bash
mi-bak process backup.bak                    # 一键解密并解压
mi-bak process backup.bak ./processed_files  # 指定输出目录
mi-bak process backup.bak -p mypassword      # 使用密码解压
mi-bak process backup.bak -k                 # 保留临时文件
```

### 批量处理目录

在目录中批量处理备份文件（支持 `.bak` 和 `.ab`）：

```bash
mi-bak batch <输入目录> [输出目录] [选项]
```

选项：
- `-p, --password <password>` - 备份文件密码（如果有）
- `-r, --recursive` - 递归处理子目录中的备份文件
- `-k, --keep-temp` - 保留临时文件（解密后的 `.ab` 文件和中间 TAR 文件）

说明：
- 自动识别 `.bak` 与 `.ab` 文件：`.bak` 会先解密再解压，`.ab` 直接解压。
- 每个输入文件会在输出位置生成一个目录：`<文件名>_processed`。
- 若未指定输出目录，则结果写回到输入文件所在目录。

示例：
```bash
mi-bak batch ./backups                      # 扫描并处理 backups 目录下的 .bak/.ab
mi-bak batch ./backups ./out -r            # 递归处理，统一输出到 ./out
mi-bak batch ./backups -p mypassword -k    # 使用密码并保留临时文件
```

## 注意事项

- 此工具专为小米备份文件设计，可能不适用于其他类型的备份文件
- 解压功能支持标准的安卓备份格式（.ab 文件）
- 对于非常大的文件，解密和解压过程可能需要较长时间
- 如果备份文件有密码保护，必须提供正确的密码才能解压
- 文件路径中的特殊字符（如 `< > : " / \ | ? *`）会被自动替换为下划线，以避免文件系统错误
- 在Windows系统上，某些文件路径可能因长度限制而无法创建，请使用较短的输出路径

## 许可证

MIT
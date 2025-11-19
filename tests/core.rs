use std::fs::{self, File};
use std::io::{Write};

use mi_bak::{decrypt_bak_file, extract::unpack_backup};

#[test]
fn test_decrypt_marker_removal() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.bak");
    let output = dir.path().join("out.ab");
    let mut f = File::create(&input).unwrap();
    f.write_all(b"XXXX\x41\x4Ehello").unwrap();
    decrypt_bak_file(&input, &output).unwrap();
    let data = fs::read(&output).unwrap();
    assert_eq!(&data[..], b"\x41\x4Ehello");
}

#[test]
fn test_unpack_unencrypted_uncompressed() {
    use flate2::write::GzEncoder;
    use flate2::Compression;
    let dir = tempfile::tempdir().unwrap();
    let ab = dir.path().join("a.ab");
    let tar = dir.path().join("a.tar");

    // create a tiny tar.gz, then compose header + gzip data
    let tar_data = {
        let mut builder = tar::Builder::new(Vec::new());
        let mut header = tar::Header::new_gnu();
        header.set_path("file.txt").unwrap();
        header.set_size(5);
        header.set_cksum();
        builder.append(&header, &b"hello"[..]).unwrap();
        builder.into_inner().unwrap()
    };
    let mut gz = GzEncoder::new(Vec::new(), Compression::default());
    gz.write_all(&tar_data).unwrap();
    let gzip_bytes = gz.finish().unwrap();

    let mut abf = File::create(&ab).unwrap();
    write!(abf, "ANDROID BACKUP\n{}
{}
{}\n", 5, 1, "none").unwrap();
    abf.write_all(&gzip_bytes).unwrap();

    unpack_backup(&ab, &tar, None).unwrap();
    assert!(tar.exists());
}
#[test]
fn test_batch_process_directory() {
    use std::io::Write;
    use flate2::write::GzEncoder;
    use flate2::Compression;
    use tar::Builder;

    let dir = tempfile::tempdir().unwrap();
    let input_dir = dir.path().join("inputs");
    std::fs::create_dir_all(&input_dir).unwrap();

    // create two minimal .ab files
    for i in 0..2 {
        let ab = input_dir.join(format!("a{}.ab", i));
        let tar_data = {
            let mut builder = Builder::new(Vec::new());
            let mut header = tar::Header::new_gnu();
            header.set_path(format!("file{}.txt", i)).unwrap();
            header.set_size(5);
            header.set_cksum();
            builder.append(&header, &b"hello"[..]).unwrap();
            builder.into_inner().unwrap()
        };
        let mut gz = GzEncoder::new(Vec::new(), Compression::default());
        gz.write_all(&tar_data).unwrap();
        let gzip_bytes = gz.finish().unwrap();

        let mut abf = std::fs::File::create(&ab).unwrap();
        write!(abf, "ANDROID BACKUP\n{}
{}
{}\n", 5, 1, "none").unwrap();
        abf.write_all(&gzip_bytes).unwrap();
    }

    mi_bak::process_backup_directory(&input_dir, None, None, false, false).unwrap();
    for i in 0..2 {
        let out_dir = input_dir.join(format!("a{}_processed", i));
        assert!(out_dir.exists());
    }
}
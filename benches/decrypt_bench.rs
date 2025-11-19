use std::fs::File;
use std::io::Write;

use criterion::{criterion_group, criterion_main, Criterion};
use mi_bak::decrypt::decrypt_bak_file;

fn bench_decrypt(c: &mut Criterion) {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("in.bak");
    let output = dir.path().join("out.ab");

    let mut f = File::create(&input).unwrap();
    let prefix = vec![0u8; 1024];
    f.write_all(&prefix).unwrap();
    f.write_all(b"AN").unwrap();
    let payload = vec![1u8; 1024 * 1024];
    f.write_all(&payload).unwrap();

    c.bench_function("decrypt_bak_file", |b| {
        b.iter(|| {
            decrypt_bak_file(&input, &output).unwrap();
        })
    });
}

criterion_group!(benches, bench_decrypt);
criterion_main!(benches);
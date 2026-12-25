use flate2::Compression;
use flate2::write::GzEncoder;
use std::fs;
use std::path::PathBuf;

pub(super) fn scratch(tag: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("xfetch-update-test-{}-{}", tag, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create scratch");
    dir
}

pub(super) fn tarball(name: &str, payload: &[u8]) -> Vec<u8> {
    let encoder = GzEncoder::new(Vec::new(), Compression::fast());
    let mut builder = tar::Builder::new(encoder);

    let mut header = tar::Header::new_gnu();
    header.set_size(payload.len() as u64);
    header.set_mode(0o755);
    header.set_cksum();
    builder
        .append_data(&mut header, format!("./{}", name), payload)
        .expect("append");

    builder
        .into_inner()
        .expect("finish tar")
        .finish()
        .expect("finish gzip")
}

use super::super::extract_binary;
use super::support::{scratch, tarball};
use flate2::Compression;
use flate2::write::GzEncoder;
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;

// Extracts xfetch from the archive.
#[test]
fn extracts_xfetch_from_the_archive() {
    let dir = scratch("extract");
    let archive = tarball("xfetch", b"binary-bytes");
    let extracted = extract_binary(&archive, &dir).expect("extract");
    assert_eq!(fs::read(&extracted).expect("read"), b"binary-bytes");
    let mode = fs::metadata(&extracted)
        .expect("metadata")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o755);
    let _ = fs::remove_dir_all(&dir);
}

// Rejects archives without the binary.
#[test]
fn rejects_archives_without_the_binary() {
    let dir = scratch("missing");
    let archive = tarball("README.md", b"docs");
    assert!(extract_binary(&archive, &dir).is_err());
    let _ = fs::remove_dir_all(&dir);
}

// Tarball helper roundtrips.
#[test]
fn tarball_helper_roundtrips() {
    let dir = scratch("roundtrip");
    let archive = tarball("xfetch", b"payload");
    let extracted = extract_binary(&archive, &dir).expect("extract");
    assert_eq!(fs::read(extracted).expect("read"), b"payload");
    let _ = fs::remove_dir_all(&dir);
}

// Encoder writes are flushed.
#[test]
fn encoder_writes_are_flushed() {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(b"x").expect("write");
    assert!(!encoder.finish().expect("finish").is_empty());
}

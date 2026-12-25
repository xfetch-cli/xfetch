use super::*;
use std::fs;
use std::io::{Cursor, Write};
use std::path::PathBuf;

fn scratch(tag: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("xfetch-update-win-{}-{}", tag, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create scratch");
    dir
}

fn zip_with(name: &str, payload: &[u8]) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    writer
        .start_file(name, zip::write::SimpleFileOptions::default())
        .expect("start zip entry");
    writer.write_all(payload).expect("write zip entry");
    writer.finish().expect("finish zip").into_inner()
}

// Extracts xfetch exe from the archive.
#[test]
fn extracts_xfetch_exe_from_the_archive() {
    let dir = scratch("extract");
    let archive = zip_with("xfetch.exe", b"binary-bytes");
    let extracted = extract_binary(&archive, &dir).expect("extract");
    assert_eq!(fs::read(&extracted).expect("read"), b"binary-bytes");
    let _ = fs::remove_dir_all(&dir);
}

// Finds xfetch exe in a nested directory.
#[test]
fn finds_xfetch_exe_in_a_nested_directory() {
    let dir = scratch("nested");
    let archive = zip_with("stage/xfetch.exe", b"nested-bytes");
    let extracted = extract_binary(&archive, &dir).expect("extract");
    assert_eq!(fs::read(extracted).expect("read"), b"nested-bytes");
    let _ = fs::remove_dir_all(&dir);
}

// Rejects archives without the binary.
#[test]
fn rejects_archives_without_the_binary() {
    let dir = scratch("missing");
    let archive = zip_with("README.md", b"docs");
    assert!(extract_binary(&archive, &dir).is_err());
    let _ = fs::remove_dir_all(&dir);
}

// Rejects invalid archives.
#[test]
fn rejects_invalid_archives() {
    let dir = scratch("invalid");
    assert!(extract_binary(b"not a zip", &dir).is_err());
    let _ = fs::remove_dir_all(&dir);
}

// Replaces a non running target and keeps one backup.
#[test]
fn replaces_a_non_running_target_and_keeps_one_backup() {
    let dir = scratch("replace");
    let target = dir.join("xfetch.exe");
    fs::write(&target, b"old").expect("write old");
    let new_binary = dir.join(".xfetch-update-test-new");
    fs::write(&new_binary, b"new").expect("write new");

    let replaced = replace_binary(&dir, &new_binary).expect("replace");
    assert_eq!(replaced, target);
    assert_eq!(fs::read(&target).expect("read"), b"new");
    assert_eq!(
        fs::read(dir.join("xfetch.exe.bak")).expect("backup"),
        b"old"
    );
    assert!(!new_binary.exists());
    let _ = fs::remove_dir_all(&dir);
}

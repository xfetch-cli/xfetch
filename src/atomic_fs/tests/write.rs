use super::super::write_atomic;
use super::support::{names, scratch};
use std::fs;

// Write atomic replaces an existing file.
#[test]
fn write_atomic_replaces_an_existing_file() {
    let dir = scratch("write");
    let dest = dir.join("config.json");
    fs::write(&dest, b"old").expect("seed");

    write_atomic(&dest, b"new").expect("write");

    assert_eq!(fs::read(&dest).expect("read"), b"new");
    assert_eq!(names(&dir), vec!["config.json"], "no temporary must remain");
    let _ = fs::remove_dir_all(&dir);
}

// Write atomic failure in a missing directory is clean.
#[test]
fn write_atomic_failure_in_a_missing_directory_is_clean() {
    let dir = scratch("write-fail");
    let dest = dir.join("missing").join("file.json");

    assert!(write_atomic(&dest, b"data").is_err());
    assert_eq!(names(&dir), Vec::<String>::new());
    let _ = fs::remove_dir_all(&dir);
}

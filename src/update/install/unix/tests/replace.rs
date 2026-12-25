use super::super::replace_binary;
use super::support::scratch;
use std::fs;

// Replaces the binary and keeps one backup.
#[test]
fn replaces_the_binary_and_keeps_one_backup() {
    let dir = scratch("replace");
    let target = dir.join("xfetch");
    fs::write(&target, b"old").expect("write old");
    let new_binary = dir.join(".xfetch-update-test-new");
    fs::write(&new_binary, b"new").expect("write new");

    let replaced = replace_binary(&dir, &new_binary).expect("replace");
    assert_eq!(replaced, target);
    assert_eq!(fs::read(&target).expect("read"), b"new");
    assert_eq!(fs::read(dir.join("xfetch.bak")).expect("backup"), b"old");
    assert!(!new_binary.exists());

    // A second update overwrites the same backup instead of accumulating.
    let newer = dir.join(".xfetch-update-test-newer");
    fs::write(&newer, b"newest").expect("write newest");
    replace_binary(&dir, &newer).expect("replace again");
    assert_eq!(fs::read(dir.join("xfetch.bak")).expect("backup"), b"new");
    let backups: Vec<_> = fs::read_dir(&dir)
        .expect("read dir")
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().to_string_lossy().contains(".bak"))
        .collect();
    assert_eq!(backups.len(), 1, "only one backup file must exist");
    let _ = fs::remove_dir_all(&dir);
}

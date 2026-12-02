use super::*;

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xfetch-atomic-fs-{}-{}", tag, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create scratch");
    dir
}

fn names(dir: &Path) -> Vec<String> {
    let mut entries: Vec<String> = fs::read_dir(dir)
        .expect("read dir")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    entries.sort();
    entries
}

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

// Copy atomic replaces and preserves permissions.
#[test]
fn copy_atomic_replaces_and_preserves_permissions() {
    let dir = scratch("copy");
    let source = dir.join("source");
    let dest = dir.join("xfetch");
    fs::write(&source, b"binary").expect("source");
    fs::write(&dest, b"old").expect("seed");

    copy_atomic(&source, &dest).expect("copy");

    assert_eq!(fs::read(&dest).expect("read"), b"binary");
    assert_eq!(names(&dir), vec!["source", "xfetch"]);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&source, fs::Permissions::from_mode(0o755)).expect("mode");
        copy_atomic(&source, &dest).expect("copy again");
        let mode = fs::metadata(&dest).expect("metadata").permissions().mode();
        assert_eq!(mode & 0o777, 0o755);
    }

    let _ = fs::remove_dir_all(&dir);
}

// Copy atomic failure keeps the destination.
#[test]
fn copy_atomic_failure_keeps_the_destination() {
    let dir = scratch("copy-fail");
    let dest = dir.join("xfetch");
    fs::write(&dest, b"old").expect("seed");

    // A directory as source makes fs::copy fail before touching dest.
    let bad_source = dir.join("source-dir");
    fs::create_dir_all(&bad_source).expect("source dir");

    assert!(copy_atomic(&bad_source, &dest).is_err());
    assert_eq!(fs::read(&dest).expect("read"), b"old");
    assert_eq!(
        names(&dir),
        vec!["source-dir", "xfetch"],
        "the temporary must be cleaned up"
    );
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

// Temp path is hidden and next to the destination.
#[test]
fn temp_path_is_hidden_and_next_to_the_destination() {
    let dest = Path::new("/some/dir/xfetch-plugin-foo");
    let temp = temp_path(dest);
    assert_eq!(temp.parent(), dest.parent());
    let name = temp.file_name().expect("name").to_string_lossy();
    assert!(
        name.starts_with(".xfetch-plugin-foo.xfetch-tmp-"),
        "{}",
        name
    );
}

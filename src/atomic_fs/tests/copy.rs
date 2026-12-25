use super::super::copy_atomic;
use super::support::{names, scratch};
use std::fs;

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

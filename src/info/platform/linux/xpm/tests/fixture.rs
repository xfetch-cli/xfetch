use super::super::{ORIGIN_FILE, VERSION_FILE};
use std::path::{Path, PathBuf};

pub(super) fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xfetch_test_xpm_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

pub(super) fn package(db: &Path, name: &str, origin: Option<&str>) {
    let dir = db.join(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(VERSION_FILE), "1.0-1").unwrap();
    if let Some(origin) = origin {
        std::fs::write(dir.join(ORIGIN_FILE), origin).unwrap();
    }
}

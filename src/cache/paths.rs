use std::path::PathBuf;

use super::constants::{CACHE_DIR_NAME, CACHE_FILE, LOCK_FILE};

pub(super) fn cache_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(|| dirs::config_dir().unwrap_or_else(|| PathBuf::from(".")))
        .join(CACHE_DIR_NAME)
}

pub(super) fn cache_path() -> PathBuf {
    cache_dir().join(CACHE_FILE)
}

pub(super) fn lock_path() -> PathBuf {
    cache_dir().join(LOCK_FILE)
}

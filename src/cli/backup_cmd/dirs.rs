use std::path::PathBuf;

pub fn default_backup_dir() -> PathBuf {
    crate::config::config_dir().join("xfetch").join("backups")
}

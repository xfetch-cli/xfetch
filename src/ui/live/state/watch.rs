use crate::config::{Config, default_themes_dir};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

fn theme_file_path(name: &str) -> PathBuf {
    default_themes_dir().join(format!("{name}.jsonc"))
}

fn file_mtime(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).ok().and_then(|m| m.modified().ok())
}

/// Snapshot of the config + theme mtimes, used to detect edits.
#[derive(Default)]
pub(crate) struct ReloadWatch {
    config: Option<SystemTime>,
    theme: Option<SystemTime>,
}

impl ReloadWatch {
    pub(crate) fn snapshot(&mut self, config: &Config, config_path: Option<&str>) {
        self.config = config_path.and_then(|p| file_mtime(Path::new(p)));
        self.theme = config
            .theme
            .as_ref()
            .and_then(|t| file_mtime(&theme_file_path(t)));
    }

    pub(crate) fn changed(&self, config: &Config, config_path: Option<&str>) -> bool {
        let cfg_now = config_path.and_then(|p| file_mtime(Path::new(p)));
        let theme_now = config
            .theme
            .as_ref()
            .and_then(|t| file_mtime(&theme_file_path(t)));
        self.config != cfg_now || self.theme != theme_now
    }
}

use crate::config::{Config, default_themes_dir};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

fn theme_file_path(name: &str) -> PathBuf {
    default_themes_dir().join(format!("{name}.jsonc"))
}

fn file_mtime(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path)
        .ok()
        .and_then(|meta| meta.modified().ok())
}

#[derive(Default)]
pub(in crate::ui::win_daemon) struct ReloadWatch {
    config: Option<SystemTime>,
    theme: Option<SystemTime>,
}

impl ReloadWatch {
    pub(in crate::ui::win_daemon) fn snapshot(
        &mut self,
        config: &Config,
        config_path: Option<&str>,
    ) {
        self.config = config_path.and_then(|path| file_mtime(Path::new(path)));
        self.theme = config
            .theme
            .as_ref()
            .and_then(|theme| file_mtime(&theme_file_path(theme)));
    }

    pub(in crate::ui::win_daemon) fn changed(
        &self,
        config: &Config,
        config_path: Option<&str>,
    ) -> bool {
        let cfg_now = config_path.and_then(|path| file_mtime(Path::new(path)));
        let theme_now = config
            .theme
            .as_ref()
            .and_then(|theme| file_mtime(&theme_file_path(theme)));
        self.config != cfg_now || self.theme != theme_now
    }
}

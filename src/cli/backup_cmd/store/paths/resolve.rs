use std::path::{Path, PathBuf};

pub(crate) fn resolve_relative(base: Option<&Path>, value: &str) -> PathBuf {
    let expanded = expand_path(value);
    if expanded.is_absolute() {
        return expanded;
    }
    if let Some(base) = base {
        let candidate = base.join(&expanded);
        if candidate.exists() {
            return candidate;
        }
    }
    expanded
}

pub(crate) fn expand_path(value: &str) -> PathBuf {
    if value == "~" {
        return dirs::home_dir().unwrap_or_else(|| PathBuf::from(value));
    }
    if let Some(rest) = value.strip_prefix("~/")
        && let Some(home) = dirs::home_dir()
    {
        return home.join(rest);
    }
    PathBuf::from(value)
}

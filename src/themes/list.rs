use crate::config::default_themes_dir;
use std::fs;
use std::path::{Path, PathBuf};

fn extract_theme_name(path: &Path) -> Option<String> {
    path.file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.to_string())
}

pub fn list_themes() -> Result<Vec<(String, PathBuf)>, String> {
    let mut themes = Vec::new();

    let themes_dir = default_themes_dir();
    if themes_dir.is_dir() {
        let entries = fs::read_dir(&themes_dir)
            .map_err(|e| format!("Failed to read themes directory: {}", e))?;

        for entry in entries {
            let entry = entry.map_err(|e| format!("Failed to read entry: {}", e))?;
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("jsonc")
                && let Some(name) = extract_theme_name(&path)
            {
                themes.push((name, path));
            }
        }
    }

    themes.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(themes)
}

use std::fs;
use std::path::{Path, PathBuf};

use crate::commands::{COMMAND_PREFIX, EXE_EXT, default_command_dir};

pub fn list_commands() -> Result<Vec<(String, PathBuf)>, String> {
    let mut commands = Vec::new();
    let directory = default_command_dir();
    if directory.is_dir() {
        let entries = fs::read_dir(&directory)
            .map_err(|err| format!("Failed to read commands directory: {err}"))?;
        for entry in entries {
            let entry = entry.map_err(|err| format!("Failed to read entry: {err}"))?;
            let path = entry.path();
            if let Some(name) = extract_command_name(&path) {
                commands.push((name, path));
            }
        }
    }
    commands.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(commands)
}

fn extract_command_name(path: &Path) -> Option<String> {
    let filename = path.file_name()?.to_str()?;
    let name = filename.strip_prefix(COMMAND_PREFIX)?;
    if name.ends_with(".json") || name.ends_with(".bak") {
        return None;
    }
    if let Some(name) = name.strip_suffix(".wasm") {
        return Some(name.to_string());
    }
    if cfg!(target_os = "windows") {
        name.strip_suffix(EXE_EXT).map(str::to_string)
    } else {
        Some(name.to_string())
    }
}

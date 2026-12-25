use crate::cli::backup_cmd::BackupFile;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use std::collections::HashSet;
use std::path::Path;

pub(crate) fn add_file_text(
    files: &mut Vec<BackupFile>,
    seen: &mut HashSet<String>,
    role: &str,
    path: &Path,
    name: Option<&str>,
    content: &str,
) {
    let key = path.display().to_string();
    if seen.insert(key.clone()) {
        files.push(BackupFile {
            role: role.to_string(),
            path: key,
            name: name.map(str::to_string),
            encoding: None,
            content: content.to_string(),
        });
    }
}

pub(crate) fn add_file_bytes(
    files: &mut Vec<BackupFile>,
    seen: &mut HashSet<String>,
    role: &str,
    path: &Path,
    name: Option<&str>,
    bytes: &[u8],
) {
    let key = path.display().to_string();
    if seen.insert(key.clone()) {
        files.push(BackupFile {
            role: role.to_string(),
            path: key,
            name: name.map(str::to_string),
            encoding: Some("base64".to_string()),
            content: BASE64.encode(bytes),
        });
    }
}

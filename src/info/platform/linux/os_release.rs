//! `/etc/os-release` parsing used by the logo catalog resolution
//! (`crate::logos`), Linux-only.

/// Parses `ID` and `ID_LIKE` out of an os-release file.
pub fn parse_os_release(content: &str) -> (String, Vec<String>) {
    let mut id = "linux".to_string();
    let mut id_like = Vec::new();
    for line in content.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim().trim_matches('"').trim_matches('\'');
        match key {
            "ID" if !value.is_empty() => id = value.to_lowercase(),
            "ID_LIKE" => id_like = value.split_whitespace().map(|s| s.to_lowercase()).collect(),
            _ => {}
        }
    }
    (id, id_like)
}

/// `(ID, ID_LIKE)` for the running Linux distro, read from `/etc/os-release`
/// (lowercased). Falls back to `("linux", [])` when the file is missing.
#[cfg(not(target_os = "android"))]
pub fn detect_os_ids() -> (String, Vec<String>) {
    parse_os_release(&std::fs::read_to_string("/etc/os-release").unwrap_or_default())
}

#[cfg(test)]
mod tests;

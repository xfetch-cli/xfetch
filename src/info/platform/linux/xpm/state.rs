//! `xpm-aur` state file parsing and counting.

use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

const XPM_AUR_FALLBACK_DIR: &str = "/var/lib/xpm-aur";

#[derive(Debug, Default, Deserialize)]
struct AurState {
    #[serde(default)]
    packages: BTreeMap<String, AurRecord>,
}

#[derive(Debug, Default, Deserialize)]
struct AurRecord {
    #[serde(default)]
    packages: Vec<String>,
}

/// Counts the installed package outputs recorded by `xpm-aur`.
///
/// Records and split outputs that are no longer present in the xpm local
/// database are ignored, so stale sidecar entries do not inflate the count.
pub(super) fn count_xpm_aur_packages(
    state_file: &Path,
    installed: &HashSet<String>,
) -> Option<usize> {
    let text = std::fs::read_to_string(state_file).ok()?;
    let state: AurState = serde_json::from_str(&text).ok()?;

    let mut count = 0;
    for (base, record) in &state.packages {
        if record.packages.is_empty() {
            if installed.contains(base) {
                count += 1;
            }
        } else {
            count += record
                .packages
                .iter()
                .filter(|name| installed.contains(*name))
                .count();
        }
    }

    Some(count)
}

pub(super) fn xpm_aur_state_path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("XPM_AUR_STATE") {
        return Some(PathBuf::from(path));
    }
    let base = dirs::state_dir()
        .or_else(|| dirs::home_dir().map(|home| home.join(".local/state")))
        .unwrap_or_else(|| PathBuf::from(XPM_AUR_FALLBACK_DIR));
    Some(base.join("xpm-aur/state.json"))
}

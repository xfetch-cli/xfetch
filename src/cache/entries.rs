use std::collections::HashMap;
use std::fs;

use super::constants::{MAX_ENTRIES, MAX_ENTRY_AGE_SECS, MAX_VALUE_BYTES};
use super::entry::CacheEntry;
use super::paths::cache_path;
use super::time::now_epoch;

pub(super) fn load_entries() -> HashMap<String, CacheEntry> {
    let path = cache_path();
    if path.exists() {
        fs::read_to_string(&path)
            .ok()
            .and_then(|c| serde_json::from_str(&c).ok())
            .unwrap_or_default()
    } else {
        HashMap::new()
    }
}

pub(super) fn save_entries(entries: &HashMap<String, CacheEntry>) {
    let path = cache_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string(entries) {
        let _ = crate::atomic_fs::write_atomic(&path, json.as_bytes());
    }
}

pub(super) fn prune(entries: &mut HashMap<String, CacheEntry>) {
    let now = now_epoch();
    entries.retain(|_, entry| {
        entry.data.len() <= MAX_VALUE_BYTES
            && now.saturating_sub(entry.cached_at) < MAX_ENTRY_AGE_SECS
    });
    if entries.len() > MAX_ENTRIES {
        let mut oldest: Vec<(String, u64)> = entries
            .iter()
            .map(|(key, entry)| (key.clone(), entry.cached_at))
            .collect();
        oldest.sort_by_key(|(_, cached_at)| *cached_at);
        let drop_count = entries.len() - MAX_ENTRIES;
        for (key, _) in oldest.into_iter().take(drop_count) {
            entries.remove(&key);
        }
    }
}

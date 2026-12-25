use std::fs;
use std::time::Duration;

use super::constants::MAX_VALUE_BYTES;
use super::entries::{load_entries, prune, save_entries};
use super::entry::CacheEntry;
use super::lock::CacheLock;
use super::paths::{cache_dir, cache_path, lock_path};
use super::time::now_epoch;

pub fn get(key: &str, max_age: Duration) -> Option<String> {
    let entries = load_entries();
    let entry = entries.get(key)?;
    if entry.data.len() > MAX_VALUE_BYTES {
        return None;
    }
    let age_secs = now_epoch().saturating_sub(entry.cached_at);
    if Duration::from_secs(age_secs) >= max_age {
        None
    } else {
        Some(entry.data.clone())
    }
}

pub fn set(key: &str, data: &str) {
    if data.len() > MAX_VALUE_BYTES {
        return;
    }
    let Some(_lock) = CacheLock::acquire() else {
        return;
    };
    let mut entries = load_entries();
    entries.insert(
        key.to_string(),
        CacheEntry {
            data: data.to_string(),
            cached_at: now_epoch(),
        },
    );
    prune(&mut entries);
    save_entries(&entries);
}

pub fn clean() -> std::io::Result<()> {
    let path = cache_path();
    if path.exists() {
        fs::remove_file(path)?;
    }
    let _ = fs::remove_file(lock_path());
    let _ = fs::remove_dir(cache_dir());
    Ok(())
}

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

const CACHE_DIR_NAME: &str = "xfetch";
const CACHE_FILE: &str = "cache.json";
const LOCK_FILE: &str = "cache.json.lock";
/// Maximum number of cached values kept on disk.
const MAX_ENTRIES: usize = 128;
/// Maximum size of one cached value.
const MAX_VALUE_BYTES: usize = 1024 * 1024;
/// Entries older than this are dropped on the next write.
const MAX_ENTRY_AGE_SECS: u64 = 7 * 24 * 60 * 60;
/// A lock older than this is considered abandoned.
const STALE_LOCK_SECS: u64 = 30;
const LOCK_WAIT: Duration = Duration::from_millis(1500);

#[derive(Debug, Serialize, Deserialize)]
struct CacheEntry {
    data: String,
    cached_at: u64,
}

fn cache_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(|| dirs::config_dir().unwrap_or_else(|| PathBuf::from(".")))
        .join(CACHE_DIR_NAME)
}

fn cache_path() -> PathBuf {
    cache_dir().join(CACHE_FILE)
}

fn lock_path() -> PathBuf {
    cache_dir().join(LOCK_FILE)
}

fn now_epoch() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn load_entries() -> HashMap<String, CacheEntry> {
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

fn save_entries(entries: &HashMap<String, CacheEntry>) {
    let path = cache_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string(entries) {
        let _ = crate::atomic_fs::write_atomic(&path, json.as_bytes());
    }
}

/// Best-effort cross-platform lock so concurrent fetches do not lose updates.
/// The cache is disposable, so failing to take the lock only skips the write.
struct CacheLock {
    path: PathBuf,
}

impl CacheLock {
    fn acquire() -> Option<Self> {
        let path = lock_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let deadline = Instant::now() + LOCK_WAIT;
        loop {
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(mut file) => {
                    let _ = write!(file, "{}", std::process::id());
                    return Some(Self { path });
                }
                Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {
                    if lock_is_stale(&path) {
                        let _ = fs::remove_file(&path);
                        continue;
                    }
                    if Instant::now() >= deadline {
                        return None;
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(_) => return None,
            }
        }
    }
}

impl Drop for CacheLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn lock_is_stale(path: &std::path::Path) -> bool {
    fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
        .and_then(|modified| modified.elapsed().ok())
        .is_some_and(|age| age >= Duration::from_secs(STALE_LOCK_SECS))
}

fn prune(entries: &mut HashMap<String, CacheEntry>) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static MTX: Mutex<()> = Mutex::new(());
    fn lock() -> std::sync::MutexGuard<'static, ()> {
        MTX.lock().unwrap_or_else(|e| e.into_inner())
    }

    #[test]
    fn test_cache_set_get() {
        let _l = lock();
        let _ = clean();
        set("tsg_key", "tsg_value");
        let result = get("tsg_key", Duration::from_secs(60));
        assert_eq!(result, Some("tsg_value".to_string()));
        let _ = clean();
    }

    #[test]
    fn test_cache_expired() {
        let _l = lock();
        let _ = clean();
        set("te_key", "te_value");
        let result = get("te_key", Duration::from_secs(0));
        assert_eq!(result, None);
        let _ = clean();
    }

    #[test]
    fn test_cache_missing() {
        let _l = lock();
        let _ = clean();
        let result = get("missing_key", Duration::from_secs(60));
        assert_eq!(result, None);
    }

    #[test]
    fn test_clean() {
        let _l = lock();
        let _ = clean();
        set("tc_key", "tc_value");
        assert!(clean().is_ok());
        let result = get("tc_key", Duration::from_secs(60));
        assert_eq!(result, None);
    }

    #[test]
    fn oversize_values_are_ignored() {
        let _l = lock();
        let _ = clean();
        let big = "x".repeat(MAX_VALUE_BYTES + 1);
        set("big", &big);
        assert_eq!(get("big", Duration::from_secs(60)), None);
        let _ = clean();
    }
}

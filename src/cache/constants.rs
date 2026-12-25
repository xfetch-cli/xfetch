use std::time::Duration;

pub(super) const CACHE_DIR_NAME: &str = "xfetch";
pub(super) const CACHE_FILE: &str = "cache.json";
pub(super) const LOCK_FILE: &str = "cache.json.lock";
/// Maximum number of cached values kept on disk.
pub(super) const MAX_ENTRIES: usize = 128;
/// Maximum size of one cached value.
pub(super) const MAX_VALUE_BYTES: usize = 1024 * 1024;
/// Entries older than this are dropped on the next write.
pub(super) const MAX_ENTRY_AGE_SECS: u64 = 7 * 24 * 60 * 60;
/// A lock older than this is considered abandoned.
pub(super) const STALE_LOCK_SECS: u64 = 30;
pub(super) const LOCK_WAIT: Duration = Duration::from_millis(1500);

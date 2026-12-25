use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct CacheEntry {
    pub(super) data: String,
    pub(super) cached_at: u64,
}

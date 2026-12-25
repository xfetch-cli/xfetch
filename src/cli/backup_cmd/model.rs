use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub(crate) const SCHEMA_VERSION: u32 = 1;
pub(super) const BACKUP_PREFIX: &str = "xfetch-backup-";
pub(super) const SAFETY_PREFIX: &str = "pre-restore-";
pub(crate) const MAX_ASSET_BYTES: u64 = 8 * 1024 * 1024;
pub(crate) const MAX_ADDON_BYTES: u64 = 64 * 1024 * 1024;
pub(super) const MAX_TOTAL_ADDON_BYTES: u64 = 512 * 1024 * 1024;
/// Hard cap for a backup file and for its decompressed JSON.
pub(super) const MAX_RESTORE_BUNDLE_BYTES: u64 = 1024 * 1024 * 1024;
/// Hard cap for the number of entries in one bundle.
pub(super) const MAX_RESTORE_FILES: usize = 20_000;
pub(super) const ENCRYPTION_MAGIC: &[u8] = b"XFBACKUP1";

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupBundle {
    pub schema_version: u32,
    pub created_unix: u64,
    #[serde(default)]
    pub created_unix_ms: u64,
    pub created_utc: String,
    pub xfetch_version: String,
    pub config_path: String,
    pub theme: Option<String>,
    pub theme_path: Option<String>,
    pub config_providers: Vec<String>,
    pub files: Vec<BackupFile>,
    pub missing: Vec<MissingFile>,
    pub warnings: Vec<String>,
    pub resolved_config: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupFile {
    pub role: String,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encoding: Option<String>,
    pub content: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MissingFile {
    pub role: String,
    pub path: String,
    pub reason: String,
}

#[derive(Debug, Deserialize)]
pub(super) struct Route {
    #[serde(rename = "_name", default)]
    pub(super) name: Option<String>,
    pub(super) path: String,
}

#[derive(Debug)]
pub(super) struct BackupMeta {
    pub(super) path: PathBuf,
    pub(super) created_unix: u64,
    pub(super) created_unix_ms: u64,
    pub(super) created_utc: String,
    pub(super) files: usize,
    pub(super) missing: usize,
    pub(super) size: u64,
    pub(super) compressed: bool,
}

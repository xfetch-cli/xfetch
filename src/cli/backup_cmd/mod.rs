mod backup;
mod bundle;
mod dirs;
mod list;
mod model;
mod prune;
mod store;
mod validate;

pub use backup::{backup, safety_backup};
pub use dirs::default_backup_dir;
pub use list::list_backups;
pub use model::{BackupBundle, BackupFile, MissingFile};
pub use prune::prune;

pub(super) use model::{MAX_ADDON_BYTES, MAX_ASSET_BYTES, SCHEMA_VERSION};
pub(super) use store::{
    expand_path, latest_backup, latest_in_dir, load_bundle, read_optional_passphrase,
};
pub(super) use validate::validate_restored_config;

use model::{
    BACKUP_PREFIX, BackupMeta, ENCRYPTION_MAGIC, MAX_RESTORE_BUNDLE_BYTES, MAX_RESTORE_FILES,
    MAX_TOTAL_ADDON_BYTES, Route, SAFETY_PREFIX,
};

#[cfg(test)]
mod tests;

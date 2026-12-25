//! Backup and restore of installed addon artifacts around an update.

mod backup;
mod restore;

pub(super) use backup::backup_installed;
pub(crate) use backup::backup_path;
pub use restore::rollback;

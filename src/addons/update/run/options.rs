/// Options for `plugin/effects/extension update`.
#[derive(Debug, Default)]
pub struct UpdateOptions {
    /// Update every installed addon of this family.
    pub all: bool,
    /// Report only; do not install.
    pub check: bool,
    /// Reinstall even when the catalog version is not newer.
    pub force: bool,
    /// Rebuild from source instead of downloading a prebuilt artifact.
    pub source: bool,
    /// Download the prebuilt artifact even when the receipt says source.
    pub prebuilt: bool,
}

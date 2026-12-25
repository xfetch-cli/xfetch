use crate::addons::catalog::CatalogEntry;

use super::model::InstallMethod;

/// Metadata supplied when recording an install receipt.
pub struct RecordInfo<'a> {
    /// `catalog`, `local`, `repo`, `url` or `manual`.
    pub source: &'a str,
    /// Repository URL, when known.
    pub repo: Option<&'a str>,
    /// Local directory or URL for local/url/repo installs.
    pub source_path: Option<&'a str>,
    /// Explicit git reference override (tag, branch or commit).
    pub reference: Option<&'a str>,
    /// Catalog entry supplying version, SDK and fallback metadata.
    pub catalog: Option<&'a CatalogEntry>,
    /// Whether the artifact was prebuilt or compiled from source.
    pub method: InstallMethod,
}

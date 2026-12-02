use crate::hash::normalize_sha256;
use crate::wasm::manifest::Manifest;

/// Resolves the digest to enforce: an explicit `--sha256` value wins over the
/// manifest field. Both are normalized before use, so malformed digests fail
/// before anything is downloaded or written.
pub(super) fn expected_sha256(
    flag: Option<&str>,
    manifest: Option<&Manifest>,
) -> Result<Option<String>, String> {
    let value = match flag {
        Some(value) => Some(value),
        None => manifest.and_then(|manifest| manifest.sha256.as_deref()),
    };
    value.map(normalize_sha256).transpose()
}

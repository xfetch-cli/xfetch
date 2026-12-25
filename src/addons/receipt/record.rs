use crate::addons::model::AddonKind;
use crate::hash::sha256_hex;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use super::info::RecordInfo;
use super::model::{InstallReceipt, SCHEMA_VERSION};

/// Records the source and installed version after a successful install.
///
/// `source` is `catalog`, `local`, `repo`, `url` or `manual`. `source_path`
/// stores a local directory or URL; `repo` is the repository URL. A catalog
/// entry, when available, supplies the version, SDK and reference.
pub fn record(kind: AddonKind, name: &str, info: RecordInfo<'_>) -> Result<(), String> {
    let RecordInfo {
        source,
        repo,
        source_path,
        reference,
        catalog,
        method,
    } = info;
    let path = kind.installed_path(name).ok_or_else(|| {
        format!(
            "Cannot write install receipt: {} '{}' is not installed",
            kind.label(),
            name
        )
    })?;
    let runtime =
        crate::addons::runtime::artifact_runtime(&path).unwrap_or_else(|| "native".to_string());

    let previous = InstallReceipt::load(kind, name);
    let guest_version = if runtime != "native" {
        crate::addons::runtime::artifact_version(&path)
    } else {
        None
    };
    let version = catalog
        .and_then(|entry| entry.version.clone())
        .or(guest_version)
        .or_else(|| {
            previous
                .as_ref()
                .and_then(|receipt| receipt.version.clone())
        });
    let sdk_version = catalog
        .and_then(|entry| entry.sdk_version.clone())
        .or_else(|| {
            previous
                .as_ref()
                .and_then(|receipt| receipt.sdk_version.clone())
        });
    let reference = reference
        .map(str::to_string)
        .or_else(|| catalog.and_then(|entry| entry.reference.clone()))
        .or_else(|| {
            previous
                .as_ref()
                .and_then(|receipt| receipt.reference.clone())
        });
    let repo = repo
        .map(str::to_string)
        .or_else(|| catalog.and_then(|entry| entry.repo.clone()))
        .or_else(|| previous.as_ref().and_then(|receipt| receipt.repo.clone()));
    let stored_path = if matches!(source, "local" | "url" | "repo") {
        source_path
            .map(str::to_string)
            .or_else(|| previous.as_ref().and_then(|receipt| receipt.path.clone()))
            .or_else(|| catalog.and_then(|entry| entry.path.clone()))
    } else {
        catalog
            .and_then(|entry| entry.path.clone())
            .or_else(|| source_path.map(str::to_string))
            .or_else(|| previous.as_ref().and_then(|receipt| receipt.path.clone()))
    };
    let sha256 = fs::read(&path).ok().map(|bytes| sha256_hex(&bytes));

    let receipt = InstallReceipt {
        schema_version: SCHEMA_VERSION,
        kind: kind.label().to_string(),
        name: name.to_string(),
        runtime,
        version,
        sdk_version,
        source: source.to_string(),
        method: Some(method),
        repo,
        path: stored_path,
        reference,
        installed_at: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or(0),
        sha256,
    };
    receipt.write(kind, name)
}

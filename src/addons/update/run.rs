use crate::addons::catalog::{self, CatalogEntry};
use crate::addons::model::AddonKind;
use crate::addons::receipt::{self, InstallMethod, InstallReceipt};
use crate::runtime;

use super::install_all::install_one;
use super::receipt_helpers::{
    installed_manifest_version, installed_names, is_newer, meets_min_core, title,
};
use super::rollback::{backup_installed, rollback};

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

struct ReceiptOrigin {
    source: &'static str,
    repo: Option<String>,
    path: Option<String>,
    reference: Option<String>,
}

/// Updates one addon, or every installed addon when `--all` is set.
///
/// Returns `true` when at least one update was available (used by `--check`).
pub fn run(kind: AddonKind, name: Option<&str>, options: &UpdateOptions) -> Result<bool, String> {
    if options.all && name.is_some() {
        return Err("Use either an addon name or --all, not both.".to_string());
    }
    if !options.all && name.is_none() {
        return Err(format!("Specify a {} name or use --all.", kind.label()));
    }
    if options.source && options.prebuilt {
        return Err("Use either --source or --prebuilt, not both.".to_string());
    }

    let targets = if options.all {
        installed_names(kind)?
    } else {
        vec![name.expect("validated above").to_string()]
    };
    if targets.is_empty() {
        runtime::info(format!("No {} installed.", kind.plural_label()));
        return Ok(false);
    }

    let entries = catalog::all(kind)?;
    let mut any = false;
    let mut failed = 0usize;

    for target in targets {
        let entry = entries
            .iter()
            .find(|entry| entry.name == target || entry.install_name() == target)
            .cloned();
        let receipt = InstallReceipt::load(kind, &target);
        let installed_version = receipt
            .as_ref()
            .and_then(|receipt| receipt.version.clone())
            .or_else(|| installed_manifest_version(kind, &target));

        let available_version = entry.as_ref().and_then(|entry| entry.version.as_deref());
        if !options.force && !is_newer(installed_version.as_deref(), available_version) {
            runtime::info(format!(
                "{} '{}' is up to date ({}).",
                title(kind),
                target,
                installed_version.as_deref().unwrap_or("unknown")
            ));
            continue;
        }

        if let Some(entry) = &entry
            && !meets_min_core(entry)
        {
            runtime::info(format!(
                "{} '{}' requires xfetch {}, skipping.",
                title(kind),
                target,
                entry.min_xfetch_version.as_deref().unwrap_or("?")
            ));
            continue;
        }

        any = true;
        let from = installed_version.as_deref().unwrap_or("unknown");
        let to = available_version.unwrap_or("unknown");
        if options.check {
            runtime::info(format!(
                "{} '{}': {} -> {} ({})",
                title(kind),
                target,
                from,
                to,
                planned_method(receipt.as_ref(), entry.as_ref(), options)
            ));
            continue;
        }

        if receipt.is_none() && !options.force {
            eprintln!(
                "{} '{}' has no install receipt; re-run with --force to rebuild it.",
                title(kind),
                target
            );
            continue;
        }

        // Follow the recorded install method by default. --source and
        // --prebuilt override it explicitly. Local and URL installs keep
        // tracking their original source. Prebuilt failures stay fail-closed:
        // a digest, metadata or receipt error never turns into a source build.
        let receipt_method = receipt.as_ref().and_then(|receipt| receipt.method);
        let keep_source = matches!(
            receipt.as_ref().map(|receipt| receipt.source.as_str()),
            Some("local" | "url")
        );
        let prefer_prebuilt = if options.source {
            false
        } else if options.prebuilt {
            true
        } else {
            !matches!(receipt_method, Some(InstallMethod::Source))
        };
        let strict_prebuilt =
            options.prebuilt || matches!(receipt_method, Some(InstallMethod::Prebuilt));
        let allow_prebuilt = prefer_prebuilt && (!keep_source || options.prebuilt);

        if allow_prebuilt {
            if let Some(entry) = &entry {
                match crate::addons::prebuilt::resolve(kind, entry) {
                    Ok(Some(artifact)) => {
                        backup_installed(kind, &target)?;
                        match crate::addons::prebuilt::install_artifact(
                            kind, &target, &artifact, None,
                        ) {
                            Ok(()) => {
                                let origin = prebuilt_origin(receipt.as_ref(), entry);
                                if let Err(err) = receipt::record(
                                    kind,
                                    &target,
                                    receipt::RecordInfo {
                                        source: origin.source,
                                        repo: origin.repo.as_deref(),
                                        source_path: origin.path.as_deref(),
                                        reference: origin.reference.as_deref(),
                                        catalog: Some(entry),
                                        method: InstallMethod::Prebuilt,
                                    },
                                ) {
                                    failed += 1;
                                    let restored = match rollback(kind, &target) {
                                        Ok(()) => "Restored the previous installation.".to_string(),
                                        Err(rollback_err) => {
                                            format!("Rollback also failed: {rollback_err}")
                                        }
                                    };
                                    eprintln!(
                                        "{} '{}' prebuilt update failed: could not write the \
                                         install receipt: {}. {}",
                                        title(kind),
                                        target,
                                        err,
                                        restored
                                    );
                                    continue;
                                }
                                runtime::info(format!(
                                    "Updated {} '{}' from prebuilt artifact ({} -> {}).",
                                    kind.label(),
                                    target,
                                    from,
                                    to
                                ));
                            }
                            Err(err) => {
                                let _ = rollback(kind, &target);
                                failed += 1;
                                eprintln!(
                                    "{} '{}' prebuilt update failed: {}. Keeping the previous \
                                     installation; use --source to rebuild from source.",
                                    title(kind),
                                    target,
                                    err
                                );
                            }
                        }
                        continue;
                    }
                    Ok(None) => {
                        if strict_prebuilt {
                            failed += 1;
                            eprintln!(
                                "{} '{}' has no published prebuilt artifact for this platform. \
                                 Keeping the previous installation; use --source to rebuild \
                                 from source.",
                                title(kind),
                                target
                            );
                            continue;
                        }
                    }
                    Err(err) => {
                        failed += 1;
                        eprintln!(
                            "{} '{}' prebuilt lookup failed: {}. Keeping the previous \
                             installation; use --source to rebuild from source.",
                            title(kind),
                            target,
                            err
                        );
                        continue;
                    }
                }
            } else if strict_prebuilt {
                failed += 1;
                eprintln!(
                    "{} '{}' is not in the catalog; cannot install a prebuilt artifact. \
                     Keeping the previous installation; use --source to rebuild from source.",
                    title(kind),
                    target
                );
                continue;
            }
        }

        let source = match resolve_source(kind, &target, receipt.as_ref(), entry.as_ref()) {
            Ok(source) => source,
            Err(err) => {
                failed += 1;
                eprintln!("{} '{}' skipped: {}", title(kind), target, err);
                continue;
            }
        };

        backup_installed(kind, &target)?;
        if let Err(err) = source.install(kind, &target) {
            let _ = rollback(kind, &target);
            failed += 1;
            eprintln!(
                "{} '{}' update failed: {}. Keeping the previous installation.",
                title(kind),
                target,
                err
            );
            continue;
        }

        if let Err(err) = receipt::record(
            kind,
            &target,
            receipt::RecordInfo {
                source: source.label(),
                repo: source.repo(),
                source_path: source.path(),
                reference: source.reference(),
                catalog: entry.as_ref(),
                method: source.method(),
            },
        ) {
            failed += 1;
            let restored = match rollback(kind, &target) {
                Ok(()) => "Restored the previous installation.".to_string(),
                Err(rollback_err) => format!("Rollback also failed: {rollback_err}"),
            };
            eprintln!(
                "{} '{}' update failed: could not write the install receipt: {}. {}",
                title(kind),
                target,
                err,
                restored
            );
            continue;
        }
        runtime::info(format!(
            "Updated {} '{}' ({} -> {}).",
            kind.label(),
            target,
            from,
            to
        ));
    }

    if failed > 0 {
        return Err(format!(
            "{} {} update(s) failed; see the errors above.",
            failed,
            kind.label()
        ));
    }

    Ok(any)
}

fn planned_method(
    receipt: Option<&InstallReceipt>,
    entry: Option<&CatalogEntry>,
    options: &UpdateOptions,
) -> &'static str {
    if options.source {
        return InstallMethod::Source.as_str();
    }
    if options.prebuilt {
        return InstallMethod::Prebuilt.as_str();
    }
    if let Some(method) = receipt.and_then(|receipt| receipt.method) {
        return method.as_str();
    }
    match receipt.map(|receipt| receipt.source.as_str()) {
        Some("url") => InstallMethod::Prebuilt.as_str(),
        Some("local") => InstallMethod::Source.as_str(),
        _ if entry.is_some() => "auto",
        _ => InstallMethod::Source.as_str(),
    }
}

fn prebuilt_origin(previous: Option<&InstallReceipt>, entry: &CatalogEntry) -> ReceiptOrigin {
    match previous {
        Some(previous) if previous.source == "repo" => ReceiptOrigin {
            source: "repo",
            repo: previous.repo.clone().or_else(|| entry.repo.clone()),
            path: previous.path.clone(),
            reference: previous.reference.clone(),
        },
        Some(previous) if previous.source == "catalog" => ReceiptOrigin {
            source: "catalog",
            repo: previous.repo.clone().or_else(|| entry.repo.clone()),
            path: previous.path.clone().or_else(|| entry.path.clone()),
            reference: previous
                .reference
                .clone()
                .or_else(|| entry.reference.clone()),
        },
        _ => ReceiptOrigin {
            source: "catalog",
            repo: entry.repo.clone(),
            path: entry.path.clone(),
            reference: entry.reference.clone(),
        },
    }
}

/// Where the next version should be built from.
enum UpdateSource {
    Catalog(Box<CatalogEntry>),
    Local(String),
    Url(String),
    Repo {
        name: String,
        repo: Option<String>,
        reference: Option<String>,
    },
}

impl UpdateSource {
    fn install(&self, kind: AddonKind, name: &str) -> Result<(), String> {
        match self {
            Self::Catalog(entry) => install_one(
                kind,
                entry.install_name(),
                entry.repo.as_deref(),
                None,
                entry.reference.as_deref(),
            ),
            Self::Local(path) => install_one(kind, path, None, None, None),
            Self::Url(url) => install_one(kind, url, None, None, None),
            Self::Repo {
                name: source_name,
                repo,
                reference,
            } => install_one(
                kind,
                source_name,
                repo.as_deref(),
                None,
                reference.as_deref(),
            )
            .or_else(|_| {
                // Some receipts store the installed name separately from the
                // package name; retry with the requested name.
                install_one(kind, name, repo.as_deref(), None, reference.as_deref())
            }),
        }
    }

    fn label(&self) -> &'static str {
        match self {
            Self::Catalog(_) => "catalog",
            Self::Local(_) => "local",
            Self::Url(_) => "url",
            Self::Repo { .. } => "repo",
        }
    }

    fn repo(&self) -> Option<&str> {
        match self {
            Self::Catalog(entry) => entry.repo.as_deref(),
            Self::Repo { repo, .. } => repo.as_deref(),
            Self::Local(_) | Self::Url(_) => None,
        }
    }

    fn path(&self) -> Option<&str> {
        match self {
            Self::Catalog(entry) => entry.path.as_deref(),
            Self::Local(path) | Self::Url(path) => Some(path),
            Self::Repo { name, .. } => Some(name),
        }
    }

    fn reference(&self) -> Option<&str> {
        match self {
            Self::Catalog(entry) => entry.reference.as_deref(),
            Self::Repo { reference, .. } => reference.as_deref(),
            Self::Local(_) | Self::Url(_) => None,
        }
    }

    fn method(&self) -> InstallMethod {
        match self {
            Self::Url(_) => InstallMethod::Prebuilt,
            Self::Local(path) if std::path::Path::new(path).is_file() => InstallMethod::Prebuilt,
            Self::Catalog(_) | Self::Repo { .. } | Self::Local(_) => InstallMethod::Source,
        }
    }
}

fn resolve_source(
    _kind: AddonKind,
    name: &str,
    receipt: Option<&InstallReceipt>,
    entry: Option<&CatalogEntry>,
) -> Result<UpdateSource, String> {
    if let Some(receipt) = receipt {
        match receipt.source.as_str() {
            "local" => {
                let path = receipt
                    .path
                    .clone()
                    .ok_or_else(|| "receipt has no local path".to_string())?;
                return Ok(UpdateSource::Local(path));
            }
            "url" => {
                let url = receipt
                    .path
                    .clone()
                    .ok_or_else(|| "receipt has no URL".to_string())?;
                return Ok(UpdateSource::Url(url));
            }
            "repo" => {
                return Ok(UpdateSource::Repo {
                    name: receipt.path.clone().unwrap_or_else(|| name.to_string()),
                    repo: receipt.repo.clone(),
                    reference: receipt.reference.clone(),
                });
            }
            _ => {}
        }
    }

    if let Some(entry) = entry {
        return Ok(UpdateSource::Catalog(Box::new(entry.clone())));
    }

    Ok(UpdateSource::Repo {
        name: name.to_string(),
        repo: receipt.and_then(|receipt| receipt.repo.clone()),
        reference: receipt.and_then(|receipt| receipt.reference.clone()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn receipt(source: &str, method: Option<InstallMethod>) -> InstallReceipt {
        InstallReceipt {
            schema_version: receipt::SCHEMA_VERSION,
            kind: "plugin".to_string(),
            name: "demo".to_string(),
            runtime: "native".to_string(),
            version: Some("0.1.0".to_string()),
            sdk_version: None,
            source: source.to_string(),
            method,
            repo: Some("https://github.com/example/plugins.git".to_string()),
            path: Some("plugins/demo".to_string()),
            reference: Some("dev".to_string()),
            installed_at: 1,
            sha256: None,
        }
    }

    fn entry() -> CatalogEntry {
        CatalogEntry {
            name: "demo".to_string(),
            description: String::new(),
            version: Some("0.2.0".to_string()),
            kind: None,
            runtime: None,
            path: Some("plugins/demo".to_string()),
            install: None,
            guest_runtime: None,
            capabilities: None,
            repo: Some("https://github.com/example/plugins.git".to_string()),
            reference: Some("main".to_string()),
            sdk_version: None,
            min_xfetch_version: None,
            category: None,
        }
    }

    // Update plans follow the recorded method unless flags override it.
    #[test]
    fn planned_method_prefers_recorded_method_unless_forced() {
        let mut options = UpdateOptions::default();
        let recorded = receipt("catalog", Some(InstallMethod::Source));
        assert_eq!(
            planned_method(Some(&recorded), Some(&entry()), &options),
            "source"
        );
        let recorded = receipt("catalog", Some(InstallMethod::Prebuilt));
        assert_eq!(
            planned_method(Some(&recorded), Some(&entry()), &options),
            "prebuilt"
        );
        options.source = true;
        assert_eq!(
            planned_method(
                Some(&receipt("catalog", Some(InstallMethod::Prebuilt))),
                Some(&entry()),
                &options
            ),
            "source"
        );
        options.source = false;
        options.prebuilt = true;
        assert_eq!(
            planned_method(
                Some(&receipt("catalog", Some(InstallMethod::Source))),
                Some(&entry()),
                &options
            ),
            "prebuilt"
        );
    }

    // Prebuilt updates preserve the original repo origin and reference.
    #[test]
    fn prebuilt_update_preserves_repo_origin() {
        let previous = receipt("repo", Some(InstallMethod::Source));
        let origin = prebuilt_origin(Some(&previous), &entry());
        assert_eq!(origin.source, "repo");
        assert_eq!(
            origin.repo.as_deref(),
            Some("https://github.com/example/plugins.git")
        );
        assert_eq!(origin.path.as_deref(), Some("plugins/demo"));
        assert_eq!(origin.reference.as_deref(), Some("dev"));
    }
}

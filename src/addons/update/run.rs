use crate::addons::catalog::{self, CatalogEntry};
use crate::addons::model::AddonKind;
use crate::addons::receipt::{self, InstallReceipt};
use crate::runtime;

use super::install_all::install_one;
use super::receipt_helpers::{
    installed_manifest_version, installed_names, is_newer, meets_min_core, title,
};
use super::rollback::backup_installed;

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
            runtime::info(format!("{} '{}': {} -> {}", title(kind), target, from, to));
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

        // Prefer the published artifact so updating does not need a toolchain.
        // Local and URL installs keep tracking their original source.
        let keep_source = matches!(
            receipt.as_ref().map(|receipt| receipt.source.as_str()),
            Some("local" | "url")
        );
        if !options.source
            && !keep_source
            && let Some(entry) = &entry
        {
            match crate::addons::prebuilt::resolve(kind, entry) {
                Ok(Some(artifact)) => {
                    backup_installed(kind, &target)?;
                    match crate::addons::prebuilt::install(kind, &target, entry, &artifact, None) {
                        Ok(()) => {
                            runtime::info(format!(
                                "Updated {} '{}' from prebuilt artifact ({} -> {}).",
                                kind.label(),
                                target,
                                from,
                                to
                            ));
                            continue;
                        }
                        Err(err) => {
                            eprintln!(
                                "{} '{}' prebuilt update failed: {}. Rebuilding from source.",
                                title(kind),
                                target,
                                err
                            );
                        }
                    }
                }
                Ok(None) => {}
                Err(err) => {
                    eprintln!(
                        "{} '{}' prebuilt lookup failed: {}. Rebuilding from source.",
                        title(kind),
                        target,
                        err
                    );
                }
            }
        }

        let source = match resolve_source(kind, &target, receipt.as_ref(), entry.as_ref()) {
            Ok(source) => source,
            Err(err) => {
                eprintln!("{} '{}' skipped: {}", title(kind), target, err);
                continue;
            }
        };

        backup_installed(kind, &target)?;
        if let Err(err) = source.install(kind, &target) {
            eprintln!(
                "{} '{}' update failed: {}. Keeping the previous installation.",
                title(kind),
                target,
                err
            );
            continue;
        }

        receipt::record(
            kind,
            &target,
            source.label(),
            source.repo(),
            source.path(),
            entry.as_ref(),
        )?;
        runtime::info(format!(
            "Updated {} '{}' ({} -> {}).",
            kind.label(),
            target,
            from,
            to
        ));
    }

    Ok(any)
}

/// Where the next version should be built from.
enum UpdateSource {
    Catalog(Box<CatalogEntry>),
    Local(String),
    Url(String),
    Repo { name: String, repo: Option<String> },
}

impl UpdateSource {
    fn install(&self, kind: AddonKind, name: &str) -> Result<(), String> {
        match self {
            Self::Catalog(entry) => {
                install_one(kind, entry.install_name(), entry.repo.as_deref(), None)
            }
            Self::Local(path) => install_one(kind, path, None, None),
            Self::Url(url) => install_one(kind, url, None, None),
            Self::Repo {
                name: source_name,
                repo,
            } => install_one(kind, source_name, repo.as_deref(), None).or_else(|_| {
                // Some receipts store the installed name separately from the
                // package name; retry with the requested name.
                install_one(kind, name, repo.as_deref(), None)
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
    })
}

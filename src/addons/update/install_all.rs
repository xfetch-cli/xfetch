use crate::addons::catalog;
use crate::addons::model::AddonKind;
use crate::addons::receipt;
use crate::addons::report::{InstallReport, SkippedAddon};
use crate::runtime;

/// Installs every addon advertised by the catalog, skipping installed ones
/// unless `force` is set.
///
/// A failure installing one addon never aborts the rest of the run: the error
/// is recorded in the report and the loop continues with the next addon. The
/// caller prints the final installed/not-installed summary.
pub fn install_all(kind: AddonKind, force: bool, json: bool) -> Result<InstallReport, String> {
    let entries = catalog::all(kind)?;
    let mut report = InstallReport::default();

    for entry in entries {
        let name = entry.install_name().to_string();
        if !force && kind.installed_path(&name).is_some() {
            if !json {
                runtime::info(format!(
                    "Skipping {} '{}' (already installed).",
                    kind.label(),
                    name
                ));
            }
            report.skipped.push(SkippedAddon::already_installed(name));
            continue;
        }

        match install_one(
            kind,
            &name,
            entry.repo.as_deref(),
            None,
            entry.reference.as_deref(),
        ) {
            Ok(()) => {
                if let Err(err) = receipt::record(
                    kind,
                    &name,
                    "catalog",
                    entry.repo.as_deref(),
                    entry.path.as_deref(),
                    Some(&entry),
                ) {
                    runtime::warn(format!(
                        "Installed {} '{}' but the install receipt could not be written: {}",
                        kind.label(),
                        name,
                        err
                    ));
                }
                if !json {
                    runtime::info(format!("Installed {} '{}'.", kind.label(), name));
                }
                report.installed.push(name);
            }
            Err(err) => {
                if !json {
                    runtime::warn(format!(
                        "Failed to install {} '{}': {}",
                        kind.label(),
                        name,
                        err
                    ));
                }
                report.skipped.push(SkippedAddon::new(name, err));
            }
        }
    }

    Ok(report)
}

pub(super) fn install_one(
    kind: AddonKind,
    source: &str,
    repo: Option<&str>,
    sha256: Option<&str>,
    reference: Option<&str>,
) -> Result<(), String> {
    match kind {
        AddonKind::Plugin => crate::plugins::install_plugin(source, repo, sha256, reference),
        AddonKind::Effect => crate::effects::install_effect(source, repo, sha256, reference),
        AddonKind::Extension => {
            crate::extensions::install_extension(source, repo, sha256, reference)
        }
        AddonKind::Command => crate::commands::install_command(source, repo, sha256, reference),
        AddonKind::Layer => crate::layers::install_layer(source, repo, sha256),
    }
}

use crate::addons::catalog;
use crate::addons::model::AddonKind;
use crate::addons::receipt;
use crate::runtime;

/// Installs every addon advertised by the catalog, skipping installed ones
/// unless `force` is set. Returns the names that were installed.
pub fn install_all(kind: AddonKind, force: bool, json: bool) -> Result<Vec<String>, String> {
    let entries = catalog::all(kind)?;
    if entries.is_empty() {
        if !json {
            runtime::info(format!(
                "No {} available in the catalog.",
                kind.plural_label()
            ));
        }
        return Ok(Vec::new());
    }

    let mut installed = 0usize;
    let mut skipped = 0usize;
    let mut installed_names = Vec::new();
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
            skipped += 1;
            continue;
        }

        install_one(kind, &name, entry.repo.as_deref(), None)?;
        receipt::record(
            kind,
            &name,
            "catalog",
            entry.repo.as_deref(),
            entry.path.as_deref(),
            Some(&entry),
        )?;
        if !json {
            runtime::info(format!("Installed {} '{}'.", kind.label(), name));
        }
        installed += 1;
        installed_names.push(name);
    }

    if !json {
        runtime::info(format!(
            "Installed {} {}; skipped {} already installed.",
            installed,
            kind.plural_label(),
            skipped
        ));
    }
    Ok(installed_names)
}

pub(super) fn install_one(
    kind: AddonKind,
    source: &str,
    repo: Option<&str>,
    sha256: Option<&str>,
) -> Result<(), String> {
    match kind {
        AddonKind::Plugin => crate::plugins::install_plugin(source, repo, sha256),
        AddonKind::Effect => crate::effects::install_effect(source, repo, sha256),
        AddonKind::Extension => crate::extensions::install_extension(source, repo, sha256),
        AddonKind::Command => crate::commands::install_command(source, repo, sha256),
        AddonKind::Layer => crate::layers::install_layer(source, repo, sha256),
    }
}

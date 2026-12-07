use super::super::super::{BackupFile, MAX_ADDON_BYTES, MAX_TOTAL_ADDON_BYTES, MissingFile};
use super::files::{add_file_bytes, add_file_text};
use crate::addons::model::AddonKind;
use std::collections::HashSet;
use std::fs;

pub(crate) fn collect_addons(
    files: &mut Vec<BackupFile>,
    missing: &mut Vec<MissingFile>,
    warnings: &mut Vec<String>,
    seen: &mut HashSet<String>,
) {
    let mut total = 0u64;
    for kind in [
        AddonKind::Plugin,
        AddonKind::Effect,
        AddonKind::Extension,
        AddonKind::Command,
        AddonKind::Layer,
    ] {
        let installed = match kind {
            AddonKind::Plugin => crate::plugins::list_plugins(),
            AddonKind::Effect => crate::effects::list_effects(),
            AddonKind::Extension => crate::extensions::list_extensions(),
            AddonKind::Command => crate::commands::list_commands(),
            AddonKind::Layer => crate::layers::list_layers(),
        };
        let installed = match installed {
            Ok(installed) => installed,
            Err(err) => {
                warnings.push(format!("could not list {}: {}", kind.plural_label(), err));
                continue;
            }
        };

        for (name, path) in installed {
            let label = format!("{}:{}", kind.label(), name);
            if let Ok(metadata) = fs::metadata(&path) {
                if metadata.len() > MAX_ADDON_BYTES {
                    warnings.push(format!(
                        "skipping {} artifact ({} > {} bytes)",
                        label,
                        metadata.len(),
                        MAX_ADDON_BYTES
                    ));
                } else if total + metadata.len() > MAX_TOTAL_ADDON_BYTES {
                    warnings.push(format!(
                        "skipping {} artifact (addon backup size limit reached)",
                        label
                    ));
                } else if let Ok(bytes) = fs::read(&path) {
                    total += bytes.len() as u64;
                    add_file_bytes(files, seen, "addon-artifact", &path, Some(&label), &bytes);
                }
            }

            let manifest = kind.directory().join(kind.manifest_name(&name));
            if manifest.is_file()
                && let Ok(content) = fs::read_to_string(&manifest)
            {
                add_file_text(
                    files,
                    seen,
                    "addon-manifest",
                    &manifest,
                    Some(&label),
                    &content,
                );
            }
            let receipt = kind.receipt_path(&name);
            if receipt.is_file()
                && let Ok(content) = fs::read_to_string(&receipt)
            {
                add_file_text(
                    files,
                    seen,
                    "addon-receipt",
                    &receipt,
                    Some(&label),
                    &content,
                );
            } else {
                missing.push(MissingFile {
                    role: "addon-receipt".to_string(),
                    path: receipt.display().to_string(),
                    reason: "receipt not found".to_string(),
                });
            }
        }
    }
}

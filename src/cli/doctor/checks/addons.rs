use super::push;
use crate::addons::model::AddonKind;
use crate::cli::doctor::report::Status;

pub(crate) fn check_addons(checks: &mut Vec<crate::cli::doctor::Check>) {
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
        match installed {
            Ok(entries) => {
                let total = entries.len();
                let receipts = entries
                    .iter()
                    .filter(|(name, _)| kind.receipt_path(name).is_file())
                    .count();
                let status = if total > 0 && receipts < total {
                    Status::Warn
                } else {
                    Status::Ok
                };
                push(
                    checks,
                    "addons",
                    kind.plural_label(),
                    status,
                    format!(
                        "{total} installed, {receipts} with install receipt, {}",
                        kind.directory().display()
                    ),
                );
            }
            Err(err) => push(checks, "addons", kind.plural_label(), Status::Warn, err),
        }
    }
}

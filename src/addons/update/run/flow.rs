use crate::addons::catalog;
use crate::addons::model::AddonKind;
use crate::addons::update::receipt_helpers::installed_names;
use crate::runtime;

use super::options::UpdateOptions;
use super::status::TargetStatus;
use super::target::process_target;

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
        match process_target(kind, &target, entry.as_ref(), options)? {
            TargetStatus::Unavailable => {}
            TargetStatus::Available => any = true,
            TargetStatus::Failed => {
                any = true;
                failed += 1;
            }
        }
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

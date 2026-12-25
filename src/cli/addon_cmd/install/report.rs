use crate::addons;
use crate::addons::model::AddonKind;
use crate::error::XFetchError;
use crate::runtime;

/// Prints the final `install --all` report for prebuilt and source installs.
///
/// A single failing addon never stops the run: the report always lists what
/// was installed, what was already present and what could not be installed.
pub(crate) fn print_all_report(
    kind: AddonKind,
    report: &addons::report::InstallReport,
    json: bool,
    prebuilt: bool,
) -> Result<(), XFetchError> {
    if json {
        let installed: Vec<serde_json::Value> = report
            .installed
            .iter()
            .map(|name| {
                serde_json::json!({
                    "name": name,
                    "path": kind
                        .installed_path(name)
                        .map(|path| path.display().to_string())
                        .unwrap_or_default(),
                })
            })
            .collect();
        let skipped: Vec<serde_json::Value> = report
            .skipped
            .iter()
            .map(|skipped| {
                serde_json::json!({
                    "name": skipped.name,
                    "reason": skipped.reason,
                })
            })
            .collect();
        crate::cli::output::print_json(&serde_json::json!({
            "schema_version": crate::cli::output::JSON_SCHEMA_VERSION,
            "status": "installed",
            "kind": kind.label(),
            "installed": installed,
            "skipped": skipped,
            "failed": report.failure_count(),
        }))?;
    } else if report.installed.is_empty() && report.skipped.is_empty() {
        runtime::info(format!(
            "No {} available in the catalog.",
            kind.plural_label()
        ));
    } else {
        addons::report::print_install_summary(kind, report);
    }

    if report.installed.is_empty() && report.failure_count() > 0 {
        let hint = if prebuilt {
            "Publish the missing artifacts or run with --source to build from source."
        } else {
            "Check the errors above."
        };
        return Err(XFetchError::Addon(format!(
            "No {} could be installed. {}",
            kind.plural_label(),
            hint
        )));
    }
    Ok(())
}

use crate::cli::output;
use crate::error::XFetchError;
use crate::runtime;
use crate::update::UpdateOutcome;

pub(super) fn report_json(outcome: &UpdateOutcome, check: bool) -> Result<(), XFetchError> {
    let value = match outcome {
        UpdateOutcome::UpToDate { current, latest } => serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "status": "up-to-date",
            "current": current.to_string(),
            "latest": latest.to_string(),
            "update_available": false,
        }),
        UpdateOutcome::UpdateAvailable {
            current,
            latest,
            method,
            command,
        } => serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "status": "update-available",
            "current": current.to_string(),
            "latest": latest.to_string(),
            "method": method,
            "command": command,
            "update_available": true,
        }),
        UpdateOutcome::Updated { from, to, path } => serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "status": "updated",
            "current": from.to_string(),
            "latest": to.to_string(),
            "path": path.display().to_string(),
            "update_available": false,
        }),
        UpdateOutcome::Manual { message } => serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "status": "manual",
            "message": message,
            "update_available": false,
        }),
    };
    output::print_json(&value)?;
    if check && matches!(outcome, UpdateOutcome::UpdateAvailable { .. }) {
        return Err(XFetchError::Exit(crate::error::EXIT_GENERIC));
    }
    Ok(())
}

pub(super) fn report_human(outcome: UpdateOutcome) -> Result<(), XFetchError> {
    match outcome {
        UpdateOutcome::UpToDate { current, latest } => {
            runtime::info(format!(
                "xfetch {} is up to date (latest v{}).",
                current, latest
            ));
        }
        UpdateOutcome::UpdateAvailable {
            current,
            latest,
            method,
            command,
        } => {
            println!("xfetch {} -> v{} available ({}).", current, latest, method);
            println!("  {}", command);
            return Err(XFetchError::Exit(crate::error::EXIT_GENERIC));
        }
        UpdateOutcome::Updated { from, to, path } => {
            runtime::info(format!(
                "Updated xfetch {} -> {} ({})",
                from,
                to,
                path.display()
            ));
        }
        UpdateOutcome::Manual { message } => println!("{}", message),
    }
    Ok(())
}

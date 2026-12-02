use super::validate::validate_config_file;
use crate::cli::args::Cli;
use crate::cli::output::print_json;
use crate::error::XFetchError;
use crate::runtime;
use std::io::IsTerminal;
use std::path::Path;
use std::process::Command;

pub(super) fn reset_config(path: &Path, yes: bool, cli: &Cli) -> Result<(), XFetchError> {
    if path.exists() && !yes {
        if std::io::stdin().is_terminal() {
            eprint!(
                "Replace '{}' with the built-in defaults? [y/N]: ",
                path.display()
            );
            let mut answer = String::new();
            std::io::stdin()
                .read_line(&mut answer)
                .map_err(|err| XFetchError::Fatal(format!("cannot read confirmation: {err}")))?;
            if !matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes") {
                return Ok(());
            }
        } else {
            return Err(XFetchError::Usage(
                "refusing to reset the config without --yes in non-interactive mode".to_string(),
            ));
        }
    }

    let safety = crate::cli::backup_cmd::safety_backup(Some(path.display().to_string()))?;
    crate::config::write_default_config(path).map_err(XFetchError::Config)?;

    if cli.json {
        return print_json(&serde_json::json!({
            "schema_version": 1,
            "path": path.display().to_string(),
            "status": "reset",
            "safety_backup": safety.as_ref().map(|path| path.display().to_string()),
        }));
    }
    runtime::info(format!("Config reset to defaults: {}", path.display()));
    if let Some(safety) = safety {
        runtime::info(format!("Safety backup: {}", safety.display()));
    }
    Ok(())
}

pub(super) fn edit_config(path: &Path, cli: &Cli) -> Result<(), XFetchError> {
    let safety = crate::cli::backup_cmd::safety_backup(Some(path.display().to_string()))?;
    let editor = std::env::var("VISUAL")
        .or_else(|_| std::env::var("EDITOR"))
        .map_err(|_| XFetchError::Usage("set $VISUAL or $EDITOR to edit the config".to_string()))?;
    let status = Command::new(&editor)
        .arg(path)
        .status()
        .map_err(|err| XFetchError::Fatal(format!("cannot run '{}': {err}", editor)))?;
    if !status.success() {
        return Err(XFetchError::Fatal(format!(
            "editor '{}' exited with status {}",
            editor, status
        )));
    }

    validate_config_file(path)?;
    if cli.json {
        return print_json(&serde_json::json!({
            "schema_version": 1,
            "path": path.display().to_string(),
            "status": "edited",
            "safety_backup": safety.as_ref().map(|path| path.display().to_string()),
        }));
    }
    runtime::info(format!("Config edited and validated: {}", path.display()));
    if let Some(safety) = safety {
        runtime::info(format!("Safety backup: {}", safety.display()));
    }
    Ok(())
}

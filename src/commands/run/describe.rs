use std::time::Duration;

use crate::addons::runtime::{self, GuestKind};

use super::output::CommandDescription;
use super::parse::parse_description;
use super::path::command_path;

/// Asks an installed command to describe itself through the command API.
/// This executes the addon and is only called from an explicit TUI action.
pub fn describe_command(name: &str) -> Result<CommandDescription, String> {
    let path = command_path(name)?;
    let info = runtime::describe_artifact(&path)
        .ok()
        .flatten()
        .and_then(|described| described.info);
    let admin = info.as_ref().map(|info| {
        serde_json::json!({
            "name": info.name.as_deref().unwrap_or(name),
            "version": info.version.as_deref().unwrap_or_default(),
            "description": info.description.as_deref().unwrap_or_default(),
        })
    });
    let request = serde_json::json!({
        "version": 1,
        "kind": "command",
        "command": name,
        "args": [],
        "cwd": std::env::current_dir().ok().map(|path| path.display().to_string()),
        "env": {},
        "operation": "describe",
        "admin": admin,
    });
    let request = serde_json::to_vec(&request)
        .map_err(|err| format!("Failed to serialize command request: {err}"))?;

    let output = if runtime::is_guest_artifact(&path) {
        runtime::execute(&path, GuestKind::Command, &request, None)?
    } else {
        let timeout = info
            .as_ref()
            .map(|info| Duration::from_millis(info.timeout_ms))
            .unwrap_or(Duration::from_secs(30));
        let output = crate::subprocess::run_cmd_with_stdin_timeout(
            &path,
            &[],
            Some(&request),
            Some(timeout),
        )
        .ok_or_else(|| format!("Failed to run command '{}'", path.display()))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(if stderr.is_empty() {
                format!("Command '{name}' exited with status {}", output.status)
            } else {
                stderr
            });
        }
        output.stdout
    };

    parse_description(name, &output)
}

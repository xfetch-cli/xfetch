use std::path::Path;
use std::time::Duration;

use crate::addons::runtime::{self, GuestKind};

use super::output::CommandOutput;
use super::path::command_path;

/// Runs an installed command addon with positional arguments.
pub fn run_command(name: &str, args: &[String]) -> Result<CommandOutput, String> {
    let path = command_path(name)?;

    let request = serde_json::json!({
        "version": 1,
        "kind": "command",
        "command": name,
        "args": args,
        "cwd": std::env::current_dir().ok().map(|path| path.display().to_string()),
        "env": {},
    });
    let request = serde_json::to_vec(&request)
        .map_err(|err| format!("Failed to serialize command request: {err}"))?;

    if runtime::is_guest_artifact(&path) {
        let output = runtime::execute(&path, GuestKind::Command, &request, None)?;
        return Ok(CommandOutput::from_bytes(&output));
    }

    let timeout = Duration::from_secs(30);
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let output = crate::subprocess::run_cmd_with_stdin_timeout(
        Path::new(&path),
        &arg_refs,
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

    Ok(CommandOutput::from_bytes(&output.stdout))
}

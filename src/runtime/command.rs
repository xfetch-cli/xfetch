use std::process::{Command, ExitStatus, Stdio};

use super::capture::{capture_active, emit_output};

/// Runs a child process, inheriting the terminal normally or capturing its
/// stdout/stderr into the current [`capture_output`] buffer.
pub fn run_command_status(command: &mut Command) -> std::io::Result<ExitStatus> {
    if capture_active() {
        let output = command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()?;
        if !output.stdout.is_empty() {
            emit_output(false, String::from_utf8_lossy(&output.stdout).into_owned());
        }
        if !output.stderr.is_empty() {
            emit_output(true, String::from_utf8_lossy(&output.stderr).into_owned());
        }
        Ok(output.status)
    } else {
        command
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
    }
}

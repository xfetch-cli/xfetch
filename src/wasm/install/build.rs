use std::io::{IsTerminal, Write};
use std::path::Path;
use std::process::Command;
use std::sync::Mutex;

static PROMPT_LOCK: Mutex<()> = Mutex::new(());

fn confirm_build() -> Result<bool, String> {
    if std::env::var("XFETCH_ALLOW_BUILD")
        .ok()
        .is_some_and(|value| {
            matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "1" | "true" | "yes"
            )
        })
    {
        return Ok(true);
    }
    if !std::io::stdin().is_terminal() {
        return Err(
            "refusing to run a manifest build command without a terminal; set XFETCH_ALLOW_BUILD=1 to allow it"
                .to_string(),
        );
    }
    let _guard = PROMPT_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    eprint!("Run this build command? [y/N]: ");
    let _ = std::io::stderr().flush();
    let mut answer = String::new();
    std::io::stdin()
        .read_line(&mut answer)
        .map_err(|err| format!("cannot read confirmation: {err}"))?;
    Ok(matches!(
        answer.trim().to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}

/// Runs the manifest build command inside the source directory.
///
/// Build commands are not sandboxed: they run on the host with the invoking
/// user's privileges, so the exact command is printed before execution.
pub fn run_build(dir: &Path, command: &str) -> Result<(), String> {
    let warn = |message: String| {
        if crate::runtime::capture_active() {
            crate::runtime::warn_immediate(message);
        } else {
            crate::runtime::warn(message);
        }
    };
    warn(format!("Wasm build command in '{}':", dir.display()));
    warn(format!("  {}", command));
    warn(
        "WARNING: manifest build commands run on the host, unsandboxed, with your user privileges."
            .to_string(),
    );
    if !confirm_build()? {
        return Err(
            "build command cancelled; set XFETCH_ALLOW_BUILD=1 to run it non-interactively"
                .to_string(),
        );
    }

    #[cfg(unix)]
    let mut builder = {
        let mut builder = Command::new("sh");
        builder.arg("-c").arg(command);
        builder
    };
    #[cfg(windows)]
    let mut builder = {
        let mut builder = Command::new("cmd");
        builder.arg("/C").arg(command);
        builder
    };

    builder.current_dir(dir);
    let status = crate::runtime::run_command_status(&mut builder)
        .map_err(|err| format!("Failed to run build command '{}': {}", command, err))?;

    if !status.success() {
        return Err(format!("Build command failed: {}", command));
    }

    Ok(())
}

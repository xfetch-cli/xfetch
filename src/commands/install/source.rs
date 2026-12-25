use std::path::{Path, PathBuf};

use crate::commands::{COMMAND_PREFIX, default_command_dir};

pub(super) fn resolve_local_command_dir(path: &str) -> Result<PathBuf, String> {
    crate::install_support::find_local_source_dir(path, "commands")
        .ok_or_else(|| format!("Command not found locally: '{path}'"))
}

pub(super) fn build_and_install_command(
    directory: &Path,
    sha256: Option<&str>,
) -> Result<(), String> {
    let name = directory
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| "Invalid command directory name".to_string())?;

    if crate::install_support::install_guest_source(
        directory,
        "command",
        name,
        sha256,
        &default_command_dir(),
        COMMAND_PREFIX,
    )? {
        crate::addons::model::AddonKind::Command.remove_native_artifact(name);
        return Ok(());
    }
    Err(format!(
        "Command source '{}' is not a WebAssembly artifact; command addons must be wasm",
        directory.display()
    ))
}

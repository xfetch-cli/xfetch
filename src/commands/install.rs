use std::fs;
use std::path::{Path, PathBuf};

use crate::commands::{COMMAND_PREFIX, default_command_dir, default_command_repo};

fn resolve_local_command_dir(path: &str) -> Result<PathBuf, String> {
    crate::install_support::find_local_source_dir(path, "commands")
        .ok_or_else(|| format!("Command not found locally: '{path}'"))
}

pub fn install_command(
    name_or_path: &str,
    repo: Option<&str>,
    sha256: Option<&str>,
    reference: Option<&str>,
) -> Result<(), String> {
    if crate::install_support::is_url(name_or_path) {
        let name = crate::wasm::install::name_from_path(name_or_path)
            .ok_or_else(|| format!("Cannot derive a command name from URL '{name_or_path}'"))?;
        crate::install_support::validate_guest_name(&name).map_err(|err| {
            format!("Invalid command name '{name}' derived from URL '{name_or_path}': {err}")
        })?;
        crate::wasm::install::download_and_install(
            name_or_path,
            None,
            sha256,
            &default_command_dir(),
            COMMAND_PREFIX,
            &name,
            "command",
        )?;
        crate::addons::model::AddonKind::Command.remove_native_artifact(&name);
        return Ok(());
    }

    let direct = PathBuf::from(name_or_path);
    if direct.is_file() && crate::wasm::is_wasm_file(&direct) {
        let name = crate::install_support::name_from_wasm_file(&direct, COMMAND_PREFIX)
            .ok_or_else(|| format!("Cannot derive a command name from '{name_or_path}'"))?;
        crate::wasm::install::install_file(
            &direct,
            sha256,
            &default_command_dir(),
            COMMAND_PREFIX,
            &name,
            "command",
        )?;
        crate::addons::model::AddonKind::Command.remove_native_artifact(&name);
        return Ok(());
    }

    if direct.is_file() && sha256.is_some() {
        return Err(format!(
            "'{}' is not a WebAssembly artifact; --sha256 cannot be enforced for a native command",
            direct.display()
        ));
    }

    match resolve_local_command_dir(name_or_path) {
        Ok(directory) => build_and_install_command(&directory, sha256),
        Err(_) if repo.is_some() || crate::install_support::has_path_separator(name_or_path) => {
            let default_repo = default_command_repo();
            install_remote_command(
                name_or_path,
                repo.unwrap_or(&default_repo),
                sha256,
                reference,
            )
        }
        Err(_) => {
            let default_repo = default_command_repo();
            install_remote_command(name_or_path, &default_repo, sha256, reference)
        }
    }
}

fn build_and_install_command(directory: &Path, sha256: Option<&str>) -> Result<(), String> {
    let name = directory
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| "Invalid command directory name".to_string())?;

    if crate::install_support::install_wasm_source(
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

fn install_remote_command(
    name: &str,
    repo_url: &str,
    sha256: Option<&str>,
    reference: Option<&str>,
) -> Result<(), String> {
    crate::install_support::validate_repo(repo_url)?;
    let work_dir = crate::install_support::temp_work_dir(COMMAND_PREFIX, name)?;
    let temp_dir = work_dir.join("repo");

    let repo_display = repo_url.trim_end_matches(".git");
    crate::runtime::info(format!("Fetching command '{name}' from {repo_display}..."));

    if let Err(err) =
        crate::install_support::clone_repository(repo_url, &temp_dir, "command", reference)
    {
        let _ = fs::remove_dir_all(&work_dir);
        return Err(err);
    }

    let command_path = crate::install_support::find_remote_source_dir(&temp_dir, name, "commands");

    let Some(command_path) = command_path else {
        let _ = fs::remove_dir_all(&work_dir);
        return Err(format!(
            "Command '{name}' not found in repository '{repo_display}'.\n\
             Available commands live in the repository root or under commands/commands"
        ));
    };

    let result = build_and_install_command(&command_path, sha256);
    let _ = fs::remove_dir_all(&work_dir);
    result
}

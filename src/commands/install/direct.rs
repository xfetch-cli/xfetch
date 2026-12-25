use std::path::PathBuf;

use crate::commands::{COMMAND_PREFIX, default_command_dir, default_command_repo};

use super::remote::install_remote_command;
use super::source::{build_and_install_command, resolve_local_command_dir};

pub fn install_command(
    name_or_path: &str,
    repo: Option<&str>,
    sha256: Option<&str>,
    reference: Option<&str>,
) -> Result<(), String> {
    if crate::install_support::is_url(name_or_path) {
        let name = crate::addons::runtime::name_from_path(name_or_path)
            .ok_or_else(|| format!("Cannot derive a command name from URL '{name_or_path}'"))?;
        crate::install_support::validate_guest_name(&name).map_err(|err| {
            format!("Invalid command name '{name}' derived from URL '{name_or_path}': {err}")
        })?;
        crate::addons::runtime::download_install(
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
    if direct.is_file() && crate::addons::runtime::is_guest_artifact(&direct) {
        let name = crate::install_support::name_from_wasm_file(&direct, COMMAND_PREFIX)
            .ok_or_else(|| format!("Cannot derive a command name from '{name_or_path}'"))?;
        crate::addons::runtime::install_file(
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

    if direct.is_file() {
        return Err(format!(
            "'{}' is not a guest artifact accepted by an installed runtime layer. Install one with 'xfetch install wasm' or use a native addon source directory.",
            direct.display()
        ));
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

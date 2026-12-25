use super::build_and_install_extension;
use super::remote::install_remote_extension;
use super::source::resolve_local_extension_dir;
use crate::extensions::{DEFAULT_EXTENSION_REPO, EXTENSION_PREFIX, default_extension_dir};
use std::path::PathBuf;

pub fn install_extension(
    name_or_path: &str,
    repo: Option<&str>,
    sha256: Option<&str>,
    reference: Option<&str>,
) -> Result<(), String> {
    // Direct URL: download a prebuilt wasm artifact from a release.
    if crate::install_support::is_url(name_or_path) {
        let name = crate::addons::runtime::name_from_path(name_or_path).ok_or_else(|| {
            format!(
                "Cannot derive an extension name from URL '{}'",
                name_or_path
            )
        })?;
        crate::install_support::validate_guest_name(&name).map_err(|err| {
            format!(
                "Invalid extension name '{}' derived from URL '{}': {}",
                name, name_or_path, err
            )
        })?;
        crate::addons::runtime::download_install(
            name_or_path,
            None,
            sha256,
            &default_extension_dir(),
            EXTENSION_PREFIX,
            &name,
            "extension",
        )?;
        crate::addons::model::AddonKind::Extension.remove_native_artifact(&name);
        return Ok(());
    }

    // Direct wasm file.
    let direct = PathBuf::from(name_or_path);
    if direct.is_file() && crate::addons::runtime::is_guest_artifact(&direct) {
        let name = crate::install_support::name_from_wasm_file(&direct, EXTENSION_PREFIX)
            .ok_or_else(|| format!("Cannot derive an extension name from '{}'", name_or_path))?;
        crate::addons::runtime::install_file(
            &direct,
            sha256,
            &default_extension_dir(),
            EXTENSION_PREFIX,
            &name,
            "extension",
        )?;
        crate::addons::model::AddonKind::Extension.remove_native_artifact(&name);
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
            "'{}' is not a WebAssembly artifact; --sha256 cannot be enforced for a native \
             extension install",
            direct.display()
        ));
    }

    let ext_dir = resolve_local_extension_dir(name_or_path);

    match ext_dir {
        Ok(dir) => build_and_install_extension(&dir, name_or_path, sha256),
        Err(_) if repo.is_some() || crate::install_support::has_path_separator(name_or_path) => {
            let default_repo = DEFAULT_EXTENSION_REPO;
            let repo_url = repo.unwrap_or(default_repo);
            install_remote_extension(name_or_path, repo_url, sha256, reference)
        }
        Err(_) => install_remote_extension(name_or_path, DEFAULT_EXTENSION_REPO, sha256, reference),
    }
}

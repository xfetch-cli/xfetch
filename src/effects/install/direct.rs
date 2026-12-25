use super::build_and_install_effect;
use super::remote::install_remote_effect;
use super::source::resolve_local_effect_dir;
use crate::effects::{EFFECT_PREFIX, default_effect_dir, default_effect_repo};
use std::path::PathBuf;

pub fn install_effect(
    name_or_path: &str,
    repo: Option<&str>,
    sha256: Option<&str>,
    reference: Option<&str>,
) -> Result<(), String> {
    // Direct URL: download a prebuilt wasm artifact from a release.
    if crate::install_support::is_url(name_or_path) {
        let name = crate::addons::runtime::name_from_path(name_or_path)
            .ok_or_else(|| format!("Cannot derive an effect name from URL '{}'", name_or_path))?;
        crate::install_support::validate_guest_name(&name).map_err(|err| {
            format!(
                "Invalid effect name '{}' derived from URL '{}': {}",
                name, name_or_path, err
            )
        })?;
        crate::addons::runtime::download_install(
            name_or_path,
            None,
            sha256,
            &default_effect_dir(),
            EFFECT_PREFIX,
            &name,
            "effect",
        )?;
        crate::addons::model::AddonKind::Effect.remove_native_artifact(&name);
        return Ok(());
    }

    // Direct wasm file.
    let direct = PathBuf::from(name_or_path);
    if direct.is_file() && crate::addons::runtime::is_guest_artifact(&direct) {
        let name = crate::install_support::name_from_wasm_file(&direct, EFFECT_PREFIX)
            .ok_or_else(|| format!("Cannot derive an effect name from '{}'", name_or_path))?;
        crate::addons::runtime::install_file(
            &direct,
            sha256,
            &default_effect_dir(),
            EFFECT_PREFIX,
            &name,
            "effect",
        )?;
        crate::addons::model::AddonKind::Effect.remove_native_artifact(&name);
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
             effect install",
            direct.display()
        ));
    }

    let effect_dir = resolve_local_effect_dir(name_or_path);

    match effect_dir {
        Ok(dir) => build_and_install_effect(&dir, name_or_path, sha256),
        Err(_) if repo.is_some() || crate::install_support::has_path_separator(name_or_path) => {
            let default_repo = default_effect_repo();
            let repo_url = repo.unwrap_or(default_repo.as_str());
            install_remote_effect(name_or_path, repo_url, sha256, reference)
        }
        Err(_) => {
            let default_repo = default_effect_repo();
            install_remote_effect(name_or_path, default_repo.as_str(), sha256, reference)
        }
    }
}

use std::path::PathBuf;

use crate::addons::install::infer_name;
use crate::addons::model::AddonKind;
use crate::layers::{LAYER_PREFIX, default_layer_dir, default_layer_repo};

use super::cleanup::remove_native_runtime;
use super::native::install_native_file;
use super::remote::install_remote_layer;
use super::source::{build_and_install_layer, local_layer_name, resolve_local_layer_dir};

pub fn install_layer(
    name_or_path: &str,
    repo: Option<&str>,
    sha256: Option<&str>,
) -> Result<(), String> {
    if crate::install_support::is_url(name_or_path) {
        let name = infer_name(AddonKind::Layer, name_or_path, None).map_err(|err| {
            format!("Cannot derive a layer name from URL '{name_or_path}': {err}")
        })?;
        crate::addons::runtime::download_install(
            name_or_path,
            None,
            sha256,
            &default_layer_dir(),
            LAYER_PREFIX,
            &name,
            "layer",
        )?;
        remove_native_runtime(&name);
        return Ok(());
    }

    let direct = PathBuf::from(name_or_path);
    if direct.is_file() && crate::addons::runtime::is_guest_artifact(&direct) {
        let name = crate::install_support::name_from_wasm_file(&direct, LAYER_PREFIX)
            .ok_or_else(|| format!("Cannot derive a layer name from '{name_or_path}'"))?;
        crate::install_support::validate_guest_name(&name)?;
        crate::addons::runtime::install_file(
            &direct,
            sha256,
            &default_layer_dir(),
            LAYER_PREFIX,
            &name,
            "layer",
        )?;
        remove_native_runtime(&name);
        return Ok(());
    }

    if direct.is_file() {
        let name = infer_name(AddonKind::Layer, name_or_path, None)?;
        return install_native_file(&direct, &name, sha256);
    }

    match resolve_local_layer_dir(name_or_path) {
        Ok(directory) => {
            let name = local_layer_name(&directory)?;
            build_and_install_layer(&directory, &name, sha256)
        }
        Err(_) if repo.is_some() || crate::install_support::has_path_separator(name_or_path) => {
            let default_repo = default_layer_repo();
            install_remote_layer(name_or_path, repo.unwrap_or(&default_repo), sha256)
        }
        Err(_) => {
            let default_repo = default_layer_repo();
            install_remote_layer(name_or_path, &default_repo, sha256)
        }
    }
}

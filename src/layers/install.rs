use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::addons::install::infer_name;
use crate::addons::model::AddonKind;
use crate::layers::{
    LAYER_PREFIX, default_layer_dir, default_layer_repo, layer_binary_name, layer_manifest_name,
    layer_wasm_name,
};

const CARGO_CMD: &str = "cargo";
const CARGO_TOML: &str = "Cargo.toml";
const TARGET_RELEASE: &str = "target/release";
const ENV_CARGO_NET_GIT_FETCH_WITH_CLI: &str = "CARGO_NET_GIT_FETCH_WITH_CLI";

fn resolve_local_layer_dir(path: &str) -> Result<PathBuf, String> {
    crate::install_support::find_local_source_dir(path, "layers")
        .ok_or_else(|| format!("Layer not found locally: '{path}'"))
}

pub fn install_layer(
    name_or_path: &str,
    repo: Option<&str>,
    sha256: Option<&str>,
) -> Result<(), String> {
    if crate::install_support::is_url(name_or_path) {
        let name = infer_name(AddonKind::Layer, name_or_path, None).map_err(|err| {
            format!("Cannot derive a layer name from URL '{name_or_path}': {err}")
        })?;
        crate::wasm::install::download_and_install(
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
    if direct.is_file() && crate::wasm::is_wasm_file(&direct) {
        let name = crate::install_support::name_from_wasm_file(&direct, LAYER_PREFIX)
            .ok_or_else(|| format!("Cannot derive a layer name from '{name_or_path}'"))?;
        crate::install_support::validate_guest_name(&name)?;
        crate::wasm::install::install_file(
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

fn local_layer_name(directory: &Path) -> Result<String, String> {
    let canonical = fs::canonicalize(directory).unwrap_or_else(|_| directory.to_path_buf());
    canonical
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_string)
        .ok_or_else(|| "Invalid layer directory name".to_string())
}

fn install_native_file(path: &Path, name: &str, sha256: Option<&str>) -> Result<(), String> {
    let bytes =
        fs::read(path).map_err(|err| format!("Failed to read '{}': {err}", path.display()))?;
    if let Some(expected) = sha256 {
        crate::hash::verify_sha256(&bytes, expected)?;
    }
    let dest_dir = default_layer_dir();
    fs::create_dir_all(&dest_dir)
        .map_err(|err| format!("Failed to create layer directory: {err}"))?;
    let dest = dest_dir.join(layer_binary_name(name));
    crate::atomic_fs::copy_atomic(path, &dest)
        .map_err(|err| format!("Failed to copy layer binary: {err}"))?;
    remove_wasm_runtime(name);
    crate::runtime::info(format!(
        "Installed layer '{}' to {} (native executable, unsandboxed)",
        name,
        dest.display()
    ));
    Ok(())
}

fn build_and_install_layer(
    directory: &Path,
    name: &str,
    sha256: Option<&str>,
) -> Result<(), String> {
    crate::install_support::validate_guest_name(name)?;

    if crate::install_support::install_wasm_source(
        directory,
        "layer",
        name,
        sha256,
        &default_layer_dir(),
        LAYER_PREFIX,
    )? {
        remove_native_runtime(name);
        return Ok(());
    }

    if sha256.is_some() {
        return Err(format!(
            "Layer source '{}' is not a WebAssembly artifact; --sha256 cannot be \
             enforced. Remove --sha256 for a native layer install, or install a wasm \
             artifact.",
            directory.display()
        ));
    }

    if !directory.join(CARGO_TOML).exists() {
        return Err(format!(
            "No Cargo.toml found in '{}'; a native layer source must be a Cargo crate",
            directory.display()
        ));
    }

    crate::runtime::info(format!(
        "Building layer '{name}' (native executable, unsandboxed)..."
    ));
    let status = Command::new(CARGO_CMD)
        .args(["build", "--release"])
        .env(ENV_CARGO_NET_GIT_FETCH_WITH_CLI, "true")
        .current_dir(directory)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|err| format!("Failed to run cargo: {err}"))?;
    if !status.success() {
        return Err("Cargo build failed".to_string());
    }

    let binary_name = layer_binary_name(name);
    let mut candidates = vec![directory.join(TARGET_RELEASE).join(&binary_name)];
    let mut current = directory.parent();
    while let Some(dir) = current {
        candidates.push(dir.join(TARGET_RELEASE).join(&binary_name));
        current = dir.parent();
    }
    let built = candidates
        .into_iter()
        .find(|path| path.is_file())
        .ok_or_else(|| {
            format!(
                "Built binary not found at '{}' or any workspace target ancestor",
                directory.join(TARGET_RELEASE).join(&binary_name).display()
            )
        })?;

    let dest_dir = default_layer_dir();
    fs::create_dir_all(&dest_dir)
        .map_err(|err| format!("Failed to create layer directory: {err}"))?;
    let dest = dest_dir.join(&binary_name);
    crate::atomic_fs::copy_atomic(&built, &dest)
        .map_err(|err| format!("Failed to copy layer binary: {err}"))?;
    remove_wasm_runtime(name);
    crate::runtime::info(format!(
        "Installed layer '{name}' to {} (native executable, unsandboxed)",
        dest.display()
    ));
    Ok(())
}

fn remove_native_runtime(name: &str) {
    let _ = fs::remove_file(default_layer_dir().join(layer_binary_name(name)));
}

fn remove_wasm_runtime(name: &str) {
    let directory = default_layer_dir();
    let _ = fs::remove_file(directory.join(layer_wasm_name(name)));
    let _ = fs::remove_file(directory.join(layer_manifest_name(name)));
}

pub(super) fn repo_root_layer_source(root: &Path, name: &str) -> Option<PathBuf> {
    for manifest_name in ["xfetch-layer.json", "layer.json"] {
        let manifest_path = root.join(manifest_name);
        if manifest_path.is_file() {
            let text = fs::read_to_string(&manifest_path).ok()?;
            let value: serde_json::Value = serde_json::from_str(&text).ok()?;
            let declared = value.get("name").and_then(|value| value.as_str());
            return (declared == Some(name)).then(|| root.to_path_buf());
        }
    }
    root.join(CARGO_TOML).is_file().then(|| root.to_path_buf())
}

fn install_remote_layer(name: &str, repo_url: &str, sha256: Option<&str>) -> Result<(), String> {
    crate::install_support::validate_guest_name(name)?;
    crate::install_support::validate_repo(repo_url)?;
    let work_dir = crate::install_support::temp_work_dir(LAYER_PREFIX, name)?;
    let temp_dir = work_dir.join("repo");

    let repo_display = repo_url.trim_end_matches(".git");
    crate::runtime::info(format!("Fetching layer '{name}' from {repo_display}..."));

    if let Err(err) = crate::install_support::clone_repository(repo_url, &temp_dir, "layer", None) {
        let _ = fs::remove_dir_all(&work_dir);
        return Err(err);
    }

    let layer_path = crate::install_support::find_remote_source_dir(&temp_dir, name, "commands")
        .or_else(|| crate::install_support::find_remote_source_dir(&temp_dir, name, "layers"))
        .or_else(|| repo_root_layer_source(&temp_dir, name));
    let Some(layer_path) = layer_path else {
        let _ = fs::remove_dir_all(&work_dir);
        return Err(format!(
            "Layer '{name}' not found in repository '{repo_display}'.\n\
             A layer source must live under <name>, commands/<name>, layers/<name>, or \
             the repository root with a matching xfetch-layer.json"
        ));
    };

    let result = build_and_install_layer(&layer_path, name, sha256);
    let _ = fs::remove_dir_all(&work_dir);
    result
}

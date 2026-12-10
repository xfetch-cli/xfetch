//! Effect installer (`xfetch effects install`), mirror of the plugin
//! installer: builds an effect crate and copies its binary to
//! `~/.config/xfetch/effects/`.

use crate::effects::{
    CARGO_CMD, CARGO_TOML, EFFECT_PREFIX, ENV_CARGO_NET_GIT_FETCH_WITH_CLI, TARGET_RELEASE,
    default_effect_dir, default_effect_repo, effect_binary_name,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn resolve_local_effect_dir(path: &str) -> Result<PathBuf, String> {
    crate::install_support::find_local_source_dir(path, "effects")
        .ok_or_else(|| format!("Effect not found locally: '{}'", path))
}

pub fn install_effect(
    name_or_path: &str,
    repo: Option<&str>,
    sha256: Option<&str>,
    reference: Option<&str>,
) -> Result<(), String> {
    // Direct URL: download a prebuilt wasm artifact from a release.
    if crate::install_support::is_url(name_or_path) {
        let name = crate::wasm::install::name_from_path(name_or_path)
            .ok_or_else(|| format!("Cannot derive an effect name from URL '{}'", name_or_path))?;
        crate::install_support::validate_guest_name(&name).map_err(|err| {
            format!(
                "Invalid effect name '{}' derived from URL '{}': {}",
                name, name_or_path, err
            )
        })?;
        crate::wasm::install::download_and_install(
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
    if direct.is_file() && crate::wasm::is_wasm_file(&direct) {
        let name = crate::install_support::name_from_wasm_file(&direct, EFFECT_PREFIX)
            .ok_or_else(|| format!("Cannot derive an effect name from '{}'", name_or_path))?;
        crate::wasm::install::install_file(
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

fn build_and_install_effect(
    effect_dir: &Path,
    name: &str,
    sha256: Option<&str>,
) -> Result<(), String> {
    let effect_name = effect_dir
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "Invalid effect directory name".to_string())?;

    if crate::install_support::install_wasm_source(
        effect_dir,
        "effect",
        effect_name,
        sha256,
        &default_effect_dir(),
        EFFECT_PREFIX,
    )? {
        crate::addons::model::AddonKind::Effect.remove_native_artifact(effect_name);
        return Ok(());
    }
    if sha256.is_some() {
        return Err(format!(
            "Effect source '{}' is not a WebAssembly artifact; --sha256 cannot be \
             enforced. Remove --sha256 for a native effect install, or install a wasm \
             artifact.",
            effect_dir.display()
        ));
    }

    if !effect_dir.join(CARGO_TOML).exists() {
        let display = effect_dir.display();
        if crate::install_support::has_path_separator(name) {
            return Err(format!("No Cargo.toml found in '{}'", display));
        }
        return Err(format!(
            "Effect '{}' not found locally and could not be fetched remotely.\n\
             No Cargo.toml found in '{}'.\n\
             Try specifying a different path or check the effect name.",
            name, display
        ));
    }

    crate::runtime::info(format!(
        "Building effect '{}' (native executable, unsandboxed)...",
        effect_name
    ));
    let status = Command::new(CARGO_CMD)
        .args(["build", "--release"])
        .env(ENV_CARGO_NET_GIT_FETCH_WITH_CLI, "true")
        .current_dir(effect_dir)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|err| format!("Failed to run cargo: {}", err))?;

    if !status.success() {
        return Err("Cargo build failed".to_string());
    }

    let binary_name = effect_binary_name(effect_name);
    let mut built_binary_candidates = vec![effect_dir.join(TARGET_RELEASE).join(&binary_name)];

    let mut current = effect_dir.parent();
    while let Some(dir) = current {
        built_binary_candidates.push(dir.join(TARGET_RELEASE).join(&binary_name));
        current = dir.parent();
    }

    let built_binary = built_binary_candidates
        .into_iter()
        .find(|path| path.is_file())
        .ok_or_else(|| {
            format!(
                "Built binary not found at '{}' or in any workspace target ancestor",
                effect_dir.join(TARGET_RELEASE).join(&binary_name).display(),
            )
        })?;

    let dest_dir = default_effect_dir();
    fs::create_dir_all(&dest_dir)
        .map_err(|err| format!("Failed to create effect directory: {}", err))?;

    let dest_path = dest_dir.join(&binary_name);
    crate::atomic_fs::copy_atomic(&built_binary, &dest_path)
        .map_err(|err| format!("Failed to copy effect binary: {}", err))?;
    crate::addons::model::AddonKind::Effect.remove_wasm_artifact(effect_name);

    crate::runtime::info(format!(
        "Installed effect '{}' to {} (native executable, unsandboxed)",
        effect_name,
        dest_path.display()
    ));
    Ok(())
}

fn install_remote_effect(
    name: &str,
    repo_url: &str,
    sha256: Option<&str>,
    reference: Option<&str>,
) -> Result<(), String> {
    crate::install_support::validate_repo(repo_url)?;
    let work_dir = crate::install_support::temp_work_dir(EFFECT_PREFIX, name)?;
    let temp_dir = work_dir.join("repo");

    let repo_display = repo_url.trim_end_matches(".git");
    crate::runtime::info(format!(
        "Fetching effect '{}' from {}...",
        name, repo_display
    ));

    if let Err(err) =
        crate::install_support::clone_repository(repo_url, &temp_dir, "effect", reference)
    {
        let _ = fs::remove_dir_all(&work_dir);
        return Err(err);
    }

    // The official repository nests effect crates under `effects/effects/`;
    // forks may keep them at the root or one level down.
    let effect_path = crate::install_support::find_remote_source_dir(&temp_dir, name, "effects");

    let Some(effect_path) = effect_path else {
        let _ = fs::remove_dir_all(&work_dir);
        return Err(format!(
            "Effect '{}' not found in repository '{}'.\n\
             Available effects can be found in the repository root or under {}/tree/main/effects",
            name, repo_display, repo_display
        ));
    };

    let result = build_and_install_effect(&effect_path, name, sha256);

    let _ = fs::remove_dir_all(&work_dir);
    result
}

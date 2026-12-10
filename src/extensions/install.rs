use crate::extensions::{
    DEFAULT_EXTENSION_REPO, EXTENSION_PREFIX, default_extension_dir, extension_binary_name,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const CARGO_CMD: &str = "cargo";
const CARGO_TOML: &str = "Cargo.toml";
const TARGET_RELEASE: &str = "target/release";
const ENV_CARGO_NET_GIT_FETCH_WITH_CLI: &str = "CARGO_NET_GIT_FETCH_WITH_CLI";

fn resolve_local_extension_dir(path: &str) -> Result<PathBuf, String> {
    crate::install_support::find_local_source_dir(path, "extensions")
        .ok_or_else(|| format!("Extension not found locally: '{}'", path))
}

pub fn install_extension(
    name_or_path: &str,
    repo: Option<&str>,
    sha256: Option<&str>,
    reference: Option<&str>,
) -> Result<(), String> {
    // Direct URL: download a prebuilt wasm artifact from a release.
    if crate::install_support::is_url(name_or_path) {
        let name = crate::wasm::install::name_from_path(name_or_path).ok_or_else(|| {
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
        crate::wasm::install::download_and_install(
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
    if direct.is_file() && crate::wasm::is_wasm_file(&direct) {
        let name = crate::install_support::name_from_wasm_file(&direct, EXTENSION_PREFIX)
            .ok_or_else(|| format!("Cannot derive an extension name from '{}'", name_or_path))?;
        crate::wasm::install::install_file(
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

fn build_and_install_extension(
    ext_dir: &Path,
    name: &str,
    sha256: Option<&str>,
) -> Result<(), String> {
    let ext_name = ext_dir
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "Invalid extension directory name".to_string())?;

    if crate::install_support::install_wasm_source(
        ext_dir,
        "extension",
        ext_name,
        sha256,
        &default_extension_dir(),
        EXTENSION_PREFIX,
    )? {
        crate::addons::model::AddonKind::Extension.remove_native_artifact(ext_name);
        return Ok(());
    }
    if sha256.is_some() {
        return Err(format!(
            "Extension source '{}' is not a WebAssembly artifact; --sha256 cannot be \
             enforced. Remove --sha256 for a native extension install, or install a wasm \
             artifact.",
            ext_dir.display()
        ));
    }

    if !ext_dir.join(CARGO_TOML).exists() {
        let display = ext_dir.display();
        if crate::install_support::has_path_separator(name) {
            return Err(format!("No Cargo.toml found in '{}'", display));
        }
        return Err(format!(
            "Extension '{}' not found locally and could not be fetched remotely.\n\
             No Cargo.toml found in '{}'.\n\
             Try specifying a different path or check the extension name.",
            name, display
        ));
    }

    crate::runtime::info(format!(
        "Building extension '{}' (native executable, unsandboxed)...",
        ext_name
    ));
    let status = Command::new(CARGO_CMD)
        .args(["build", "--release"])
        .env(ENV_CARGO_NET_GIT_FETCH_WITH_CLI, "true")
        .current_dir(ext_dir)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|err| format!("Failed to run cargo: {}", err))?;

    if !status.success() {
        return Err("Cargo build failed".to_string());
    }

    let binary_name = extension_binary_name(ext_name);
    let mut built_candidates = vec![ext_dir.join(TARGET_RELEASE).join(&binary_name)];

    let mut current = ext_dir.parent();
    while let Some(dir) = current {
        built_candidates.push(dir.join(TARGET_RELEASE).join(&binary_name));
        current = dir.parent();
    }

    let built_binary = built_candidates
        .into_iter()
        .find(|path| path.is_file())
        .ok_or_else(|| {
            format!(
                "Built binary not found at '{}' or in any workspace target ancestor",
                ext_dir.join(TARGET_RELEASE).join(&binary_name).display(),
            )
        })?;

    let dest_dir = default_extension_dir();
    fs::create_dir_all(&dest_dir)
        .map_err(|err| format!("Failed to create extension directory: {}", err))?;

    let dest_path = dest_dir.join(&binary_name);
    crate::atomic_fs::copy_atomic(&built_binary, &dest_path)
        .map_err(|err| format!("Failed to copy extension binary: {}", err))?;
    crate::addons::model::AddonKind::Extension.remove_wasm_artifact(ext_name);

    crate::runtime::info(format!(
        "Installed extension '{}' to {} (native executable, unsandboxed)",
        ext_name,
        dest_path.display()
    ));
    Ok(())
}

fn install_remote_extension(
    name: &str,
    repo_url: &str,
    sha256: Option<&str>,
    reference: Option<&str>,
) -> Result<(), String> {
    crate::install_support::validate_repo(repo_url)?;
    let work_dir = crate::install_support::temp_work_dir(EXTENSION_PREFIX, name)?;
    let temp_dir = work_dir.join("repo");

    let repo_display = repo_url.trim_end_matches(".git");
    crate::runtime::info(format!(
        "Fetching extension '{}' from {}...",
        name, repo_display
    ));

    if let Err(err) =
        crate::install_support::clone_repository(repo_url, &temp_dir, "extension", reference)
    {
        let _ = fs::remove_dir_all(&work_dir);
        return Err(err);
    }

    // The official repository nests extension crates under
    // `extensions/extensions/`; forks may keep them at the root or one level
    // down.
    let ext_path = crate::install_support::find_remote_source_dir(&temp_dir, name, "extensions");

    let Some(ext_path) = ext_path else {
        let _ = fs::remove_dir_all(&work_dir);
        return Err(format!(
            "Extension '{}' not found in repository '{}'.\n\
             Available extensions can be found in the repository root or under {}/tree/main/extensions",
            name, repo_display, repo_display
        ));
    };

    let result = build_and_install_extension(&ext_path, name, sha256);

    let _ = fs::remove_dir_all(&work_dir);
    result
}

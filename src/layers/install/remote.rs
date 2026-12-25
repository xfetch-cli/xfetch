use std::fs;
use std::path::{Path, PathBuf};

use crate::layers::LAYER_PREFIX;

use super::build::CARGO_TOML;
use super::source::build_and_install_layer;

pub(in crate::layers) fn repo_root_layer_source(root: &Path, name: &str) -> Option<PathBuf> {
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

pub(super) fn install_remote_layer(
    name: &str,
    repo_url: &str,
    sha256: Option<&str>,
) -> Result<(), String> {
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

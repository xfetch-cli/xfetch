use std::path::{Path, PathBuf};
use std::process::Command;

use crate::layers::layer_binary_name;

const CARGO_CMD: &str = "cargo";
pub(super) const CARGO_TOML: &str = "Cargo.toml";
const TARGET_RELEASE: &str = "target/release";
const ENV_CARGO_NET_GIT_FETCH_WITH_CLI: &str = "CARGO_NET_GIT_FETCH_WITH_CLI";

pub(super) fn cargo_build_layer(directory: &Path, name: &str) -> Result<PathBuf, String> {
    if !directory.join(CARGO_TOML).exists() {
        return Err(format!(
            "No Cargo.toml found in '{}'; a native layer source must be a Cargo crate",
            directory.display()
        ));
    }

    crate::runtime::info(format!(
        "Building layer '{name}' (native executable, unsandboxed)..."
    ));
    let mut command = Command::new(CARGO_CMD);
    command
        .args(["build", "--release"])
        .env(ENV_CARGO_NET_GIT_FETCH_WITH_CLI, "true")
        .current_dir(directory);
    let status = crate::runtime::run_command_status(&mut command)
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
    candidates
        .into_iter()
        .find(|path| path.is_file())
        .ok_or_else(|| {
            format!(
                "Built binary not found at '{}' or any workspace target ancestor",
                directory.join(TARGET_RELEASE).join(&binary_name).display()
            )
        })
}

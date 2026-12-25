use crate::plugins::{
    CARGO_CMD, ENV_CARGO_NET_GIT_FETCH_WITH_CLI, TARGET_RELEASE, plugin_binary_name,
};
use std::path::{Path, PathBuf};
use std::process::Command;

pub(super) fn build_plugin_binary(plugin_dir: &Path, plugin_name: &str) -> Result<PathBuf, String> {
    crate::runtime::info(format!(
        "Building plugin '{}' (native executable, unsandboxed)...",
        plugin_name
    ));
    let mut command = Command::new(CARGO_CMD);
    command
        .args(["build", "--release"])
        .env(ENV_CARGO_NET_GIT_FETCH_WITH_CLI, "true")
        .current_dir(plugin_dir);
    let status = crate::runtime::run_command_status(&mut command)
        .map_err(|err| format!("Failed to run cargo: {}", err))?;

    if !status.success() {
        return Err("Cargo build failed".to_string());
    }

    let binary_name = plugin_binary_name(plugin_name);
    let mut built_binary_candidates = vec![plugin_dir.join(TARGET_RELEASE).join(&binary_name)];

    let mut current = plugin_dir.parent();
    while let Some(dir) = current {
        built_binary_candidates.push(dir.join(TARGET_RELEASE).join(&binary_name));
        current = dir.parent();
    }

    built_binary_candidates
        .into_iter()
        .find(|path| path.is_file())
        .ok_or_else(|| {
            format!(
                "Built binary not found at '{}' or in any workspace target ancestor",
                plugin_dir.join(TARGET_RELEASE).join(&binary_name).display(),
            )
        })
}

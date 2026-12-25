use crate::effects::{default_effect_dir, effect_binary_name};
use std::fs;
use std::path::Path;

pub(super) fn install_built_effect(effect_name: &str, built_binary: &Path) -> Result<(), String> {
    let binary_name = effect_binary_name(effect_name);
    let dest_dir = default_effect_dir();
    fs::create_dir_all(&dest_dir)
        .map_err(|err| format!("Failed to create effect directory: {}", err))?;

    let dest_path = dest_dir.join(&binary_name);
    crate::atomic_fs::copy_atomic(built_binary, &dest_path)
        .map_err(|err| format!("Failed to copy effect binary: {}", err))?;
    crate::addons::model::AddonKind::Effect.remove_wasm_artifact(effect_name);

    crate::runtime::info(format!(
        "Installed effect '{}' to {} (native executable, unsandboxed)",
        effect_name,
        dest_path.display()
    ));
    Ok(())
}

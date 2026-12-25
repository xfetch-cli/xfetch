use super::artifact::install_built_effect;
use super::cargo::build_effect_binary;
use crate::effects::{CARGO_TOML, EFFECT_PREFIX, default_effect_dir};
use std::path::Path;

pub(crate) fn build_and_install_effect(
    effect_dir: &Path,
    name: &str,
    sha256: Option<&str>,
) -> Result<(), String> {
    let effect_name = effect_dir
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "Invalid effect directory name".to_string())?;

    if crate::install_support::install_guest_source(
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

    let built_binary = build_effect_binary(effect_dir, effect_name)?;
    install_built_effect(effect_name, &built_binary)
}

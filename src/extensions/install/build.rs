use super::artifact::install_built_extension;
use super::cargo::build_extension_binary;
use super::constants::CARGO_TOML;
use crate::extensions::{EXTENSION_PREFIX, default_extension_dir};
use std::path::Path;

pub(crate) fn build_and_install_extension(
    ext_dir: &Path,
    name: &str,
    sha256: Option<&str>,
) -> Result<(), String> {
    let ext_name = ext_dir
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "Invalid extension directory name".to_string())?;

    if crate::install_support::install_guest_source(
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

    let built_binary = build_extension_binary(ext_dir, ext_name)?;
    install_built_extension(ext_name, &built_binary)
}

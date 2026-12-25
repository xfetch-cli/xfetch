use crate::effects::effect_wasm_name;
use std::path::{Path, PathBuf};

/// Looks for a built effect wasm artifact in conventional development
/// locations (`target/wasm32-wasip1/release/xfetch-effect-<name>.wasm`) while
/// walking up from the working directory.
pub(super) fn candidate_effect_wasm_from(base: &Path, name: &str) -> Option<PathBuf> {
    let binary_name = effect_wasm_name(name);
    let mut current = Some(base);
    while let Some(dir) = current {
        for sub in ["effects", "effects/effects"] {
            let candidate = dir
                .join(sub)
                .join("target/wasm32-wasip1/release")
                .join(&binary_name);
            if candidate.is_file() {
                return Some(candidate);
            }
            let candidate = dir
                .join(sub)
                .join("target/wasm32-wasi/release")
                .join(&binary_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        current = dir.parent();
    }
    None
}

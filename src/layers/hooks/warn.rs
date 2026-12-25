use crate::runtime;

pub(super) fn warn_failure(layer: &str, stage: &str, stderr: &str) {
    if stderr.trim().is_empty() {
        runtime::warn(format!("Layer '{}' {} failed; skipped.", layer, stage));
    } else {
        runtime::warn(format!(
            "Layer '{}' {} failed; skipped: {}",
            layer,
            stage,
            stderr.trim()
        ));
    }
}

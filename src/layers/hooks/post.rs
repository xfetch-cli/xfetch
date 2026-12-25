use crate::config::{Config, LayerHook};
use crate::layers::runner;
use crate::runtime;
use xfetch_layer_api::LayerOperation;

use super::warn::warn_failure;

/// Runs the configured `post_render` layers in order. A response with `lines`
/// replaces the content for the next layer and for printing. Failures are
/// reported and skipped.
pub fn run_post_render_hooks(config: &Config, mut lines: Vec<String>) -> Vec<String> {
    if config.layers.is_empty() {
        return lines;
    }
    for hook in &config.layers {
        if !hook.has_hook(LayerHook::PostRender) {
            continue;
        }
        match runner::run_hook(
            &hook.layer,
            LayerOperation::PostRender,
            hook.args.clone(),
            None,
            Some(lines.clone()),
            hook.timeout_secs,
        ) {
            Ok(response) => {
                if response.exit_code != 0 {
                    warn_failure(&hook.layer, "post_render", &response.stderr);
                    continue;
                }
                if let Some(replacement) = response.lines {
                    lines = replacement;
                }
            }
            Err(err) => runtime::warn(format!(
                "Layer '{}' post_render skipped: {}",
                hook.layer, err
            )),
        }
    }
    lines
}

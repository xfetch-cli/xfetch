use crate::config::{Config, LayerHook};
use crate::layers::runner;
use crate::runtime;
use xfetch_layer_api::LayerOperation;

/// Runs the configured `pre_fetch` layers in order. Each successful response
/// replaces the config for the next layer and for the fetch. Failures are
/// reported and skipped so a broken layer cannot abort the fetch.
pub fn run_pre_fetch_hooks(config: &mut Config) {
    let hooks = config.layers.clone();
    if hooks.is_empty() {
        return;
    }
    for hook in hooks {
        if !hook.has_hook(LayerHook::PreFetch) {
            continue;
        }
        let original_no_color = config.no_color;
        let original_layers = config.layers.clone();
        let original_ip_fetching = config.disable_ip_fetching;
        let original_cache = config.disable_cache;
        let payload = match serde_json::to_value(&*config) {
            Ok(value) => value,
            Err(err) => {
                runtime::warn(format!(
                    "Layer '{}' pre_fetch skipped: cannot serialize config: {}",
                    hook.layer, err
                ));
                continue;
            }
        };
        match runner::run_hook(
            &hook.layer,
            LayerOperation::PreFetch,
            hook.args.clone(),
            Some(payload),
            None,
            hook.timeout_secs,
        ) {
            Ok(response) => {
                if response.exit_code != 0 {
                    warn_failure(&hook.layer, "pre_fetch", &response.stderr);
                    continue;
                }
                let Some(value) = response.config else {
                    continue;
                };
                match serde_json::from_value::<Config>(value) {
                    Ok(mut updated) => {
                        updated.no_color = original_no_color;
                        updated.layers = original_layers.clone();
                        if original_ip_fetching == Some(true) {
                            updated.disable_ip_fetching = original_ip_fetching;
                        }
                        if original_cache == Some(true) {
                            updated.disable_cache = original_cache;
                        }
                        *config = updated;
                    }
                    Err(err) => runtime::warn(format!(
                        "Layer '{}' pre_fetch returned an invalid config: {}",
                        hook.layer, err
                    )),
                }
            }
            Err(err) => runtime::warn(format!("Layer '{}' pre_fetch skipped: {}", hook.layer, err)),
        }
    }
}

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

fn warn_failure(layer: &str, stage: &str, stderr: &str) {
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

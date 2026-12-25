use crate::addons::runtime::{self, GuestKind};
use crate::config::EffectConfig;
use crate::effects::find_effect_binary;
use crate::subprocess::{guest_timeout, run_cmd_with_stdin_timeout};
use std::time::Duration;
use xfetch_effect_api::{
    EffectArgs, EffectFrame, EffectRequest, EffectResponse, parse_json_slice, to_json_vec,
};

/// Runs the configured effect over `lines` and returns its frames.
/// `Err` (missing binary, bad response, timeout) → callers skip the effect.
pub fn run_effect(config: &EffectConfig, lines: &[String]) -> Result<Vec<EffectFrame>, String> {
    let plugin = config
        .plugin
        .as_deref()
        .ok_or_else(|| "Effect has no plugin name".to_string())?;
    let path = find_effect_binary(plugin).ok_or_else(|| format!("Effect not found: {}", plugin))?;

    let request = EffectRequest::new(
        lines.to_vec(),
        EffectArgs {
            style: config.style.clone(),
            duration_ms: config.duration_ms,
            fps: config.fps,
            args: config.args.clone(),
        },
    );
    let payload = to_json_vec(&request)
        .map_err(|err| format!("Failed to serialize effect request: {}", err))?;

    // Wasm guests reuse the JSON protocol through the sandboxed runtime; an
    // absent `timeout_secs` lets the manifest's own `timeout_ms` apply.
    if runtime::is_guest_artifact(&path) {
        let timeout = config.timeout_secs.map(Duration::from_secs);
        let stdout = runtime::execute(&path, GuestKind::Effect, &payload, timeout)?;
        let response: EffectResponse = parse_json_slice(&stdout)
            .map_err(|err| format!("Failed to parse effect output: {}", err))?;
        response
            .validate()
            .map_err(|err| format!("Invalid effect response: {}", err))?;
        return Ok(response.frames);
    }

    let timeout = guest_timeout(config.timeout_secs);
    let output = run_cmd_with_stdin_timeout(&path, &[], Some(&payload), timeout).ok_or_else(
        || match timeout {
            Some(d) => format!(
                "Effect '{}' exceeded its timeout of {}s",
                plugin,
                d.as_secs()
            ),
            None => format!("Failed to run effect '{}'", plugin),
        },
    )?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(if stderr.trim().is_empty() {
            format!("Effect '{}' exited with error", plugin)
        } else {
            stderr.trim().to_string()
        });
    }

    let response: EffectResponse = parse_json_slice(&output.stdout)
        .map_err(|err| format!("Failed to parse effect output: {}", err))?;
    response
        .validate()
        .map_err(|err| format!("Invalid effect response: {}", err))?;

    Ok(response.frames)
}

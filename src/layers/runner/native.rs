use std::path::Path;
use std::time::Duration;

use xfetch_layer_api::LayerRequest;

use super::raw::RawOutput;

pub(super) fn run(
    path: &Path,
    request: &LayerRequest,
    payload: &[u8],
    argv: &[String],
    timeout: Option<Duration>,
) -> Result<RawOutput, String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let executable = path
            .metadata()
            .map(|metadata| metadata.permissions().mode() & 0o111 != 0)
            .unwrap_or(false);
        if !executable {
            return Err(format!(
                "Layer '{}' is not executable: {}",
                request.layer,
                path.display()
            ));
        }
    }

    let env: Vec<(String, String)> = request
        .env
        .iter()
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect();
    let args: Vec<&str> = argv.iter().map(String::as_str).collect();
    let output =
        crate::subprocess::run_cmd_with_stdin_and_env(path, &args, &env, Some(payload), timeout)
            .ok_or_else(|| match timeout {
                Some(duration) => format!(
                    "Layer '{}' exceeded its timeout of {}s",
                    request.layer,
                    duration.as_secs()
                ),
                None => format!("Failed to run layer '{}'", request.layer),
            })?;

    Ok(RawOutput {
        stdout: output.stdout,
        stderr: output.stderr,
        success: output.status.success(),
        code: output.status.code(),
    })
}

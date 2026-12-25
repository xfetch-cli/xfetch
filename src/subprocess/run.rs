use std::path::Path;
use std::process::Output;
use std::time::Duration;

use super::inner::run_cmd_env_inner;

/// Runs a command with piped stdout/stderr and a deadline, optionally feeding
/// `stdin_data` (used by the plugin/extension JSON protocol).
///
/// Returns `None` when the command cannot be started, fails, or does not exit
/// within `timeout` (in which case its whole process tree is killed). With
/// `timeout: None` the command may run indefinitely (historical plugin
/// behavior).
///
/// Output is collected on detached reader threads drained with a bounded
/// grace period after the child exits: on Windows, tools such as winget can
/// leave a grandchild holding the pipe, so EOF may never arrive. The wait is
/// bounded instead of hanging the fetch forever.
pub fn run_cmd_with_stdin_timeout(
    cmd: &Path,
    args: &[&str],
    stdin_data: Option<&[u8]>,
    timeout: Option<Duration>,
) -> Option<Output> {
    run_cmd_env_inner(cmd, args, None, &[], stdin_data, timeout)
}

/// Same as [`run_cmd_with_stdin_timeout`] but inherits the parent environment
/// and adds `env_extra` on top. Used by layers, which need `XFETCH_*` context
/// without rebuilding (and possibly corrupting) the inherited environment.
pub fn run_cmd_with_stdin_and_env(
    cmd: &Path,
    args: &[&str],
    env_extra: &[(String, String)],
    stdin_data: Option<&[u8]>,
    timeout: Option<Duration>,
) -> Option<Output> {
    run_cmd_env_inner(cmd, args, None, env_extra, stdin_data, timeout)
}

/// Same as [`run_cmd_with_stdin_timeout`] with explicit environment control.
///
/// `env: None` inherits the parent environment (native plugin behavior).
/// `env: Some(pairs)` clears the environment and sets exactly `pairs`, which
/// is what the wasm `exec` host operation uses to enforce `exec.env`.
#[allow(dead_code)]
pub fn run_cmd_env_with_stdin_timeout(
    cmd: &Path,
    args: &[&str],
    env: Option<&[(String, String)]>,
    stdin_data: Option<&[u8]>,
    timeout: Option<Duration>,
) -> Option<Output> {
    run_cmd_env_inner(cmd, args, env, &[], stdin_data, timeout)
}

/// Convenience wrapper with a mandatory deadline and closed stdin.
pub fn run_cmd_with_timeout(cmd: &str, args: &[&str], timeout: Duration) -> Option<Output> {
    run_cmd_with_stdin_timeout(Path::new(cmd), args, None, Some(timeout))
}

use std::io::Write;
use std::path::Path;
use std::process::{Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use super::pipe::{drain_bounded, spawn_pipe_reader};
#[cfg(unix)]
use super::precheck::binary_reachable;
use super::tree::kill_child_tree;

pub(super) fn run_cmd_env_inner(
    cmd: &Path,
    args: &[&str],
    env: Option<&[(String, String)]>,
    env_extra: &[(String, String)],
    stdin_data: Option<&[u8]>,
    timeout: Option<Duration>,
) -> Option<Output> {
    #[cfg(unix)]
    if let Some(s) = cmd.to_str()
        && !s.contains('/')
        && !binary_reachable(s)
    {
        return None;
    }
    let mut command = std::process::Command::new(cmd);
    command
        .args(args)
        .stdin(if stdin_data.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(env) = env {
        command.env_clear();
        command.envs(env.iter().map(|(name, value)| (name, value)));
    }
    if !env_extra.is_empty() {
        command.envs(env_extra.iter().map(|(name, value)| (name, value)));
    }
    let mut child = command.spawn().ok()?;

    if let (Some(mut stdin), Some(data)) = (child.stdin.take(), stdin_data) {
        // The child may exit early (e.g. invalid request): ignore the write
        // error, the wait loop reports the real status.
        let _ = stdin.write_all(data);
    }

    let out_rx = spawn_pipe_reader(child.stdout.take()?);
    let err_rx = spawn_pipe_reader(child.stderr.take()?);

    let deadline = timeout.map(|t| Instant::now() + t);
    let mut poll = Duration::from_millis(1);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if let Some(d) = deadline
                    && Instant::now() >= d
                {
                    kill_child_tree(&mut child);
                    let _ = drain_bounded(&out_rx);
                    let _ = drain_bounded(&err_rx);
                    return None;
                }
                thread::sleep(poll);
                poll = (poll * 2).min(Duration::from_millis(5));
            }
            Err(_) => {
                kill_child_tree(&mut child);
                let _ = drain_bounded(&out_rx);
                let _ = drain_bounded(&err_rx);
                return None;
            }
        }
    };

    let stdout = drain_bounded(&out_rx)?;
    let stderr = drain_bounded(&err_rx)?;
    Some(Output {
        status,
        stdout,
        stderr,
    })
}

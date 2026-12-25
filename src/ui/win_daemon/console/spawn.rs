use super::super::{ENV_WORKER, WORKER_ANIMATED, WORKER_LIVE};

pub(in crate::ui::win_daemon) fn worker_mode() -> Option<&'static str> {
    match std::env::var(ENV_WORKER).ok()?.as_str() {
        WORKER_ANIMATED => Some(WORKER_ANIMATED),
        WORKER_LIVE => Some(WORKER_LIVE),
        _ => None,
    }
}

/// Spawns the detached worker with the parent's own arguments (so the CLI and
/// config routing resolve identically) plus the worker marker.
pub(in crate::ui::win_daemon) fn spawn_worker(mode: &str) -> Option<u32> {
    let exe = std::env::current_exe().ok()?;
    let mut command = std::process::Command::new(exe);
    for arg in std::env::args_os().skip(1) {
        command.arg(arg);
    }
    command
        .env(ENV_WORKER, mode)
        .stdin(std::process::Stdio::null());
    command.spawn().ok().map(|child| child.id())
}

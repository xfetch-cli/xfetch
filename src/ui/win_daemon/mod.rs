//! Windows daemon implementations (`--daemon` and `daemon_live`).
//!
//! Windows has no `fork`/`setsid` or POSIX signals, so the Unix engine is
//! mirrored with native primitives:
//!
//! - The parent renders the first frame and spawns a worker copy of itself
//!   (`XFETCH_WIN_DAEMON_WORKER`) that inherits the console and keeps
//!   drawing pinned at the top while the shell prompt returns.
//! - `--daemon-stop` opens a named manual-reset event created by the worker
//!   and sets it; if the worker does not exit within a second it is
//!   terminated and the terminal is restored either way.
//! - Frames use ANSI escapes (DECSTBM scroll region, DECSC cursor save)
//!   after enabling `ENABLE_VIRTUAL_TERMINAL_PROCESSING`, and the worker
//!   exits when the shell leaves the console (`GetConsoleProcessList`),
//!   mirroring the Unix pty-hangup check.
//!
//! The Unix implementation (`ui/daemon.rs`, `ui/live.rs`) is untouched.

/// Environment variable that marks a spawned daemon worker and which loop it
/// must run. The worker inherits the parent's argv, so the normal CLI/config
/// routing happens again and then stops here.
pub(super) const ENV_WORKER: &str = "XFETCH_WIN_DAEMON_WORKER";
pub(super) const WORKER_ANIMATED: &str = "animated";
pub(super) const WORKER_LIVE: &str = "live";
/// How long `--daemon-stop` waits for a signalled worker before killing it.
pub(super) const STOP_WAIT_MS: u32 = 1000;

mod console;
mod live;
mod render;
#[cfg(test)]
mod tests;

pub use console::{stop_daemon, stop_live_daemon};
pub use live::draw_live_daemon;
pub use render::draw_daemon;

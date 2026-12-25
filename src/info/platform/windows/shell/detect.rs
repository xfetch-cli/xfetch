use super::process::{current_pid, process_info};
use super::walk::resolve_shell;

/// Detects the shell that launched the current process by walking the parent
/// chain with per-process queries. `None` when no known shell is found
/// (e.g. launched by Explorer); the caller falls back to env detection.
///
/// Only the ancestors are opened (typically two processes), so this stays
/// well under a millisecond instead of refreshing the whole sinf process
/// table on every fetch.
pub fn detect_shell_name() -> Option<String> {
    resolve_shell(current_pid(), process_info)
}

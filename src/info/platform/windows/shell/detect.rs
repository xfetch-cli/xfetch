use sinf::system::{ProcessRefreshKind, ProcessesToUpdate, System};

use super::labels::{SHELL_NAMES, shell_label};

/// Maximum number of ancestors to walk (guards against pathological chains).
const MAX_DEPTH: usize = 16;

/// Detects the shell that launched the current process by walking the parent
/// process chain. `None` when no known shell is found (e.g. launched by
/// Explorer); the caller falls back to env detection.
pub fn detect_shell_name() -> Option<String> {
    let mut sys = System::new().ok()?;
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    let current = sinf::system::get_current_pid().ok()?;
    let mut proc = sys.process(current)?;
    for _ in 0..MAX_DEPTH {
        let parent_pid = proc.parent()?;
        let parent = sys.process(parent_pid)?;
        let bare = parent
            .name()
            .to_string_lossy()
            .to_lowercase()
            .trim_end_matches(".exe")
            .to_string();
        if let Some(name) = SHELL_NAMES.iter().find(|s| **s == bare) {
            return Some(shell_label(name));
        }
        if bare == "explorer" {
            return None;
        }
        proc = parent;
    }
    None
}

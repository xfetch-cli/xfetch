use super::labels::{SHELL_NAMES, shell_label};
use super::process::ProcessInfo;

/// Maximum number of ancestors to walk (guards against pathological chains).
const MAX_DEPTH: usize = 16;

/// Walks the parent chain starting at `current_pid` through `lookup`: the
/// first ancestor whose executable matches a known shell wins, and
/// `explorer` (launched from the desktop) ends the walk with `None`.
/// Terminal hosts such as conhost/WindowsTerminal are skipped.
pub(super) fn resolve_shell(
    current_pid: u32,
    lookup: impl Fn(u32) -> Option<ProcessInfo>,
) -> Option<String> {
    let mut current = lookup(current_pid)?;
    for _ in 0..MAX_DEPTH {
        let parent = lookup(current.parent_pid)?;
        let bare = parent
            .name
            .to_lowercase()
            .trim_end_matches(".exe")
            .to_string();
        if let Some(name) = SHELL_NAMES.iter().find(|s| **s == bare) {
            return Some(shell_label(name));
        }
        if bare == "explorer" {
            return None;
        }
        current = parent;
    }
    None
}

use std::process::Child;

/// Kills the child. On Windows the whole descendant tree is terminated first
/// (`taskkill /T`, see `platform/windows/process.rs`), since a plain kill
/// would orphan grandchildren that keep the pipe open. On Unix the direct
/// child is killed as before.
pub(super) fn kill_child_tree(child: &mut Child) {
    #[cfg(target_os = "windows")]
    crate::info::platform::windows::process::kill_process_tree(child.id());
    let _ = child.kill();
    let _ = child.wait();
}

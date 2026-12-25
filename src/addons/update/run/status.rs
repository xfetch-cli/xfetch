/// Outcome of processing one update target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TargetStatus {
    /// No newer version (or incompatible core), so the target was skipped.
    Unavailable,
    /// An update was available and handled (or planned for `--check`).
    Available,
    /// An update was available but failed; the error was already reported.
    Failed,
}

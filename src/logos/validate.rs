use super::constants::{MAX_ART_SIZE, MAX_LINE_WIDTH};

/// Rejects control characters that could inject terminal escape sequences:
/// ESC (`\x1b`), C0/C1 controls (e.g. `\x0f`), etc. Only `\n` and `\t` are
/// allowed. The art is later printed raw to the terminal (and embedded in
/// `--gen-config`), so this is a hard gate: a compromised catalog falls back
/// to the built-in default logo instead of delivering payloads.
pub(super) fn validate_art(art: &str) -> bool {
    art.len() <= MAX_ART_SIZE
        && art
            .chars()
            .all(|c| matches!(c, '\n' | '\t') || !c.is_control())
        && art.lines().all(|l| l.chars().count() <= MAX_LINE_WIDTH)
}

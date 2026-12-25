use super::capture::write_stream;
use super::flags::{LogLevel, flags};

/// Emits a warning directly to the terminal, bypassing any active capture.
///
/// Used for interactive build-command warnings that must be visible before the
/// confirmation prompt even when the install job's output is buffered.
#[allow(dead_code)]
pub fn warn_immediate(message: impl AsRef<str>) {
    let flags = flags();
    if LogLevel::Warn > flags.log_level {
        return;
    }
    let message = message.as_ref();
    if flags.log_json {
        let line = serde_json::json!({
            "level": LogLevel::Warn.as_str(),
            "target": "xfetch",
            "message": message,
        });
        write_stream(true, &format!("{line}\n"));
        return;
    }
    write_stream(true, &format!("{message}\n"));
}

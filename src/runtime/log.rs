use super::capture::emit_output;
use super::flags::{LogLevel, flags};

/// Emits a log line at `level`. Errors are always emitted; other levels are
/// filtered by `--log-level`. `--log-json` writes JSON lines to stderr.
pub fn log_at(level: LogLevel, message: impl AsRef<str>) {
    let flags = flags();
    if level == LogLevel::Off {
        return;
    }
    if level != LogLevel::Error && level > flags.log_level {
        return;
    }

    let message = message.as_ref();
    if flags.log_json {
        let line = serde_json::json!({
            "level": level.as_str(),
            "target": "xfetch",
            "message": message,
        });
        emit_output(true, format!("{line}\n"));
        return;
    }

    let stderr = !(level == LogLevel::Info && !flags.json_output);
    emit_output(stderr, format!("{message}\n"));
}

pub fn trace(message: impl AsRef<str>) {
    log_at(LogLevel::Trace, message);
}

pub fn debug(message: impl AsRef<str>) {
    log_at(LogLevel::Debug, message);
}

pub fn info(message: impl AsRef<str>) {
    log_at(LogLevel::Info, message);
}

pub fn warn(message: impl AsRef<str>) {
    log_at(LogLevel::Warn, message);
}

pub fn error(message: impl AsRef<str>) {
    log_at(LogLevel::Error, message);
}

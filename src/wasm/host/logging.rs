//! Guest log levels and stderr forwarding.

use std::sync::OnceLock;

/// Environment variable that controls guest log verbosity.
pub const LOG_LEVEL_ENV: &str = "XFETCH_WASM_LOG_LEVEL";

/// Verbosity for guest `log` calls.
///
/// Ordered from least to most verbose so `allows` is a simple comparison.
/// The default is [`LogLevel::Warn`]: informational guest chatter stays out of
/// a normal fetch, while warnings and errors are still surfaced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Off,
    Error,
    Warn,
    Info,
    Debug,
}

impl LogLevel {
    /// Parses a case-insensitive level name.
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "off" | "none" | "silent" => Some(Self::Off),
            "error" => Some(Self::Error),
            "warn" | "warning" => Some(Self::Warn),
            "info" => Some(Self::Info),
            "debug" | "trace" => Some(Self::Debug),
            _ => None,
        }
    }

    /// Whether a message at `level` should be printed under this threshold.
    pub fn allows(self, level: LogLevel) -> bool {
        self != Self::Off && level <= self
    }

    /// Canonical wire label.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Error => "error",
            Self::Warn => "warn",
            Self::Info => "info",
            Self::Debug => "debug",
        }
    }
}

/// Guests carrying their own level names on the wire.
pub(crate) fn level_from_wire(level: &str) -> LogLevel {
    LogLevel::parse(level).unwrap_or(LogLevel::Info)
}

/// The configured log threshold, read once from the environment.
pub fn log_level() -> LogLevel {
    static LEVEL: OnceLock<LogLevel> = OnceLock::new();
    *LEVEL.get_or_init(|| {
        std::env::var(LOG_LEVEL_ENV)
            .ok()
            .and_then(|value| LogLevel::parse(&value))
            .unwrap_or(LogLevel::Warn)
    })
}

/// Prints one guest log line when the configured threshold allows it.
///
/// Shared by the core-module JSON bridge and the typed component bindings.
pub fn log_message(guest: &str, level: &str, message: &str) {
    let requested = level_from_wire(level);
    if !log_level().allows(requested) {
        return;
    }
    eprintln!("[{}] [{}] {}", guest, requested.as_str(), message);
}

//! Process-wide runtime flags shared by the CLI, addons and network probes.
//!
//! The flags are set once from the parsed CLI and are read-only afterwards.

use std::cell::RefCell;
use std::io::Write;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum LogLevel {
    Off,
    Error,
    Warn,
    #[default]
    Info,
    Debug,
    Trace,
}

impl LogLevel {
    pub const fn as_str(self) -> &'static str {
        match self {
            LogLevel::Off => "off",
            LogLevel::Error => "error",
            LogLevel::Warn => "warn",
            LogLevel::Info => "info",
            LogLevel::Debug => "debug",
            LogLevel::Trace => "trace",
        }
    }

    pub const fn includes(self, level: LogLevel) -> bool {
        self as u8 >= level as u8
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RuntimeFlags {
    pub log_level: LogLevel,
    pub log_json: bool,
    pub json_output: bool,
    pub offline: bool,
    pub no_color: bool,
}

static FLAGS: OnceLock<RuntimeFlags> = OnceLock::new();

pub fn init(flags: RuntimeFlags) {
    let _ = FLAGS.set(flags);
}

pub fn flags() -> &'static RuntimeFlags {
    FLAGS.get_or_init(RuntimeFlags::default)
}

pub fn log_level() -> LogLevel {
    flags().log_level
}

pub fn log_json() -> bool {
    flags().log_json
}

pub fn offline() -> bool {
    flags().offline
}

pub fn no_color() -> bool {
    flags().no_color
}

pub fn quiet() -> bool {
    !flags().log_level.includes(LogLevel::Info)
}

pub fn verbose() -> bool {
    flags().log_level.includes(LogLevel::Debug)
}

/// One chunk of terminal output captured by [`capture_output`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapturedOutput {
    pub stderr: bool,
    pub text: String,
}

thread_local! {
    static OUTPUT_CAPTURE: RefCell<Option<Vec<CapturedOutput>>> =
        const { RefCell::new(None) };
}

/// True when the current thread is inside a [`capture_output`] scope.
pub fn capture_active() -> bool {
    OUTPUT_CAPTURE.with(|slot| slot.borrow().is_some())
}

/// Runs `f` while buffering this thread's log lines and child-process output.
///
/// Used by parallel installer jobs so the terminal can be written later in a
/// deterministic order instead of interleaving output from different addons.
pub fn capture_output<F, T>(f: F) -> (T, Vec<CapturedOutput>)
where
    F: FnOnce() -> T,
{
    struct Restore {
        previous: Option<Vec<CapturedOutput>>,
    }

    impl Drop for Restore {
        fn drop(&mut self) {
            OUTPUT_CAPTURE.with(|slot| {
                *slot.borrow_mut() = self.previous.take();
            });
        }
    }

    let previous = OUTPUT_CAPTURE.with(|slot| slot.borrow_mut().replace(Vec::new()));
    let _restore = Restore { previous };
    let result = f();
    let captured = OUTPUT_CAPTURE
        .with(|slot| slot.borrow_mut().take())
        .unwrap_or_default();
    (result, captured)
}

/// Replays captured output chunks in order.
pub fn replay_output(output: &[CapturedOutput]) {
    for chunk in output {
        write_stream(chunk.stderr, &chunk.text);
    }
}

fn write_stream(stderr: bool, text: &str) {
    if stderr {
        let mut handle = std::io::stderr().lock();
        let _ = handle.write_all(text.as_bytes());
        let _ = handle.flush();
    } else {
        let mut handle = std::io::stdout().lock();
        let _ = handle.write_all(text.as_bytes());
        let _ = handle.flush();
    }
}

fn emit_output(stderr: bool, text: String) {
    if capture_active() {
        OUTPUT_CAPTURE.with(|slot| {
            if let Some(buffer) = slot.borrow_mut().as_mut() {
                buffer.push(CapturedOutput { stderr, text });
            }
        });
        return;
    }
    write_stream(stderr, &text);
}

/// Runs a child process, inheriting the terminal normally or capturing its
/// stdout/stderr into the current [`capture_output`] buffer.
pub fn run_command_status(command: &mut Command) -> std::io::Result<ExitStatus> {
    if capture_active() {
        let output = command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()?;
        if !output.stdout.is_empty() {
            emit_output(false, String::from_utf8_lossy(&output.stdout).into_owned());
        }
        if !output.stderr.is_empty() {
            emit_output(true, String::from_utf8_lossy(&output.stderr).into_owned());
        }
        Ok(output.status)
    } else {
        command
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
    }
}

/// Emits a warning directly to the terminal, bypassing any active capture.
///
/// Used for interactive build-command warnings that must be visible before the
/// confirmation prompt even when the install job's output is buffered.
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

#[cfg(test)]
mod tests {
    use super::*;

    // Captured output is per-thread and the scope is always restored.
    #[test]
    fn capture_output_is_thread_local() {
        let handles: Vec<_> = (0..4)
            .map(|index| {
                std::thread::spawn(move || {
                    let (_, logs) = capture_output(|| {
                        info(format!("job-{index}"));
                        warn(format!("warn-{index}"));
                    });
                    assert!(!capture_active());
                    logs
                })
            })
            .collect();
        for (index, handle) in handles.into_iter().enumerate() {
            let logs = handle.join().expect("thread");
            assert_eq!(logs.len(), 2);
            assert!(!logs[0].stderr);
            assert!(logs[0].text.contains(&format!("job-{index}")));
            assert!(logs[1].stderr);
            assert!(logs[1].text.contains(&format!("warn-{index}")));
        }
        assert!(!capture_active());
    }

    // A panic inside a captured job does not leak the capture buffer.
    #[test]
    fn capture_output_restores_after_panic() {
        let result = std::panic::catch_unwind(|| {
            capture_output(|| panic!("boom"));
        });
        assert!(result.is_err());
        assert!(!capture_active());
    }
}

use std::cell::RefCell;
use std::io::Write;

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

pub(super) fn write_stream(stderr: bool, text: &str) {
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

pub(super) fn emit_output(stderr: bool, text: String) {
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

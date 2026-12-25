use std::io::Read;
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

/// Grace period for a pipe reader to finish after the direct child exits.
/// Grandchildren that inherited the pipe may keep it open; beyond this window
/// the output is discarded (the detached reader thread is leaked) rather than
/// blocking the fetch.
const READER_GRACE: Duration = Duration::from_millis(500);

/// Spawns a thread that reads `pipe` to EOF and sends the buffer on a
/// channel. The reader is detached by design: nothing ever joins it, so a
/// pipe that never reaches EOF cannot block the caller.
pub(super) fn spawn_pipe_reader<R: Read + Send + 'static>(pipe: R) -> Receiver<Vec<u8>> {
    let (tx, rx) = channel();
    thread::spawn(move || {
        let mut buf = Vec::new();
        let mut pipe = pipe;
        let _ = pipe.read_to_end(&mut buf);
        let _ = tx.send(buf);
    });
    rx
}

/// Receives the reader's buffer, waiting at most `READER_GRACE`. Returns
/// `None` when the pipe is still open (no EOF) after the grace period.
pub(super) fn drain_bounded(rx: &Receiver<Vec<u8>>) -> Option<Vec<u8>> {
    rx.recv_timeout(READER_GRACE).ok()
}

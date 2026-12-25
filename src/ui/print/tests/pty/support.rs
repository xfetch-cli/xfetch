use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::super::super::terminal::fd_hung_up;

pub(super) static PTY_TEST_LOCK: Mutex<()> = Mutex::new(());

/// Closes the wrapped descriptor even when an assertion panics.
pub(super) struct OwnedFd(pub(super) libc::c_int);

impl Drop for OwnedFd {
    fn drop(&mut self) {
        if self.0 >= 0 {
            unsafe {
                libc::close(self.0);
            }
        }
    }
}

/// Keeps pty descriptors out of concurrently spawned child processes.
///
/// `openpty` does not set `FD_CLOEXEC`; without this, another test thread
/// calling `fork`/`exec` can inherit the master and keep the slave from
/// reporting a hangup after we close our copy.
pub(super) fn set_cloexec(fd: libc::c_int) -> Result<(), String> {
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFD) };
    if flags < 0 {
        return Err(format!(
            "fcntl(F_GETFD) failed: {}",
            std::io::Error::last_os_error()
        ));
    }
    let rc = unsafe { libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC) };
    if rc < 0 {
        return Err(format!(
            "fcntl(F_SETFD) failed: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(())
}

/// Polls until the hangup is visible. Closing the master is synchronous,
/// but an inherited descriptor from a concurrently forked child (or a
/// scheduling delay) can make the transition visible a few milliseconds
/// later; a bounded wait keeps the test deterministic without hiding a
/// genuine failure.
pub(super) fn wait_for_hangup(fd: libc::c_int) -> bool {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        if fd_hung_up(fd) {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

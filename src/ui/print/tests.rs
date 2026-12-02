use super::terminal::fd_hung_up;
use super::*;
use console::strip_ansi_codes;
use std::sync::Mutex;

static PTY_TEST_LOCK: Mutex<()> = Mutex::new(());
use std::time::{Duration, Instant};

use super::output::right_columns;

// Truncate line counts display width.
#[test]
fn truncate_line_counts_display_width() {
    let line = "秘密の距離秘密の距離";
    let out = truncate_line(line, 10);
    assert!(
        console::measure_text_width(&strip_ansi_codes(&out)) <= 10,
        "{out:?}"
    );
}

/// Closes the wrapped descriptor even when an assertion panics.
struct OwnedFd(libc::c_int);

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
fn set_cloexec(fd: libc::c_int) -> Result<(), String> {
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
fn wait_for_hangup(fd: libc::c_int) -> bool {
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

// Fd hung up tracks the pty master.
#[test]
fn test_fd_hung_up_tracks_the_pty_master() {
    let _guard = PTY_TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    let mut master: libc::c_int = -1;
    let mut slave: libc::c_int = -1;
    let rc = unsafe {
        libc::openpty(
            &mut master,
            &mut slave,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    assert_eq!(rc, 0, "openpty failed");

    let master = OwnedFd(master);
    let slave = OwnedFd(slave);
    set_cloexec(master.0).expect("mark pty master close-on-exec");
    set_cloexec(slave.0).expect("mark pty slave close-on-exec");

    assert!(!fd_hung_up(slave.0), "live pty must not report a hangup");
    drop(master);
    // Linux reports POLLHUP on the slave as soon as the master closes. macOS
    // reports the closure through I/O errors instead, and the daemon loops
    // already exit on write failure, so only assert the poll behaviour there.
    #[cfg(target_os = "linux")]
    assert!(
        wait_for_hangup(slave.0),
        "closed master must report a hangup"
    );
    #[cfg(not(target_os = "linux"))]
    let _ = wait_for_hangup(slave.0);
}

// Fd hung up detects a closed pipe.
#[test]
fn fd_hung_up_detects_a_closed_pipe() {
    let mut fds = [0; 2];
    let rc = unsafe { libc::pipe(fds.as_mut_ptr()) };
    assert_eq!(rc, 0, "pipe failed");

    let reader = OwnedFd(fds[0]);
    let writer = OwnedFd(fds[1]);
    assert!(!fd_hung_up(reader.0), "open pipe must not be hung up");
    drop(writer);
    assert!(
        wait_for_hangup(reader.0),
        "closed pipe must report a hangup"
    );
}

// Text and logo fill the terminal width.
#[test]
fn text_and_logo_fill_the_terminal_width() {
    for (term, logo, gap) in [
        (80, 5, 6),
        (80, 20, 6),
        (120, 5, 6),
        (40, 20, 6),
        (80, 20, 14),
        (80, 40, 6),
    ] {
        let (content, spacer) = right_columns(term, logo, gap);
        assert_eq!(
            content + spacer + logo,
            term,
            "term={term} logo={logo} gap={gap}"
        );
        assert_eq!(spacer, gap, "the gap must sit between text and logo");
    }
}

// Oversized logo does not underflow.
#[test]
fn oversized_logo_does_not_underflow() {
    let (content, spacer) = right_columns(10, 12, 6);
    assert_eq!(content, 0);
    assert_eq!(spacer, 0);
}

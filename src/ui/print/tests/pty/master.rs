use super::super::super::terminal::fd_hung_up;
use super::support::{OwnedFd, PTY_TEST_LOCK, set_cloexec, wait_for_hangup};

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

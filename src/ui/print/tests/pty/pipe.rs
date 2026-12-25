use super::super::super::terminal::fd_hung_up;
use super::support::{OwnedFd, wait_for_hangup};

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

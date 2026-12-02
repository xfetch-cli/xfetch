use crossterm::cursor::Show;
use crossterm::execute;
use std::io::stdout;

#[cfg(unix)]
pub(super) fn fd_hung_up(fd: i32) -> bool {
    let mut pfd = libc::pollfd {
        fd,
        // macOS does not report POLLHUP with an empty event mask; asking for
        // POLLIN keeps the hangup check working on both Linux and macOS.
        events: libc::POLLIN,
        revents: 0,
    };
    let ready = unsafe { libc::poll(&mut pfd, 1, 0) };
    ready > 0 && (pfd.revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL)) != 0
}

/// Whether the process's stdout terminal has hung up (the terminal window was
/// closed). The daemons run detached (`setsid`), so no SIGHUP arrives and they
/// would keep rendering into a dead pty forever; polling the fd lets both
/// loops notice and exit. `poll` reports `POLLHUP` with no events requested,
/// so this is a single non-blocking syscall.
#[cfg(unix)]
pub fn terminal_hung_up() -> bool {
    use std::os::fd::AsRawFd;
    fd_hung_up(stdout().as_raw_fd())
}

#[cfg(unix)]
pub fn restore_terminal() {
    let _ = execute!(stdout(), Show);
    let _ = execute!(stdout(), ResetScrollRegion);
}

#[cfg(unix)]
pub struct SetScrollRegion(pub u16, pub u16);

#[cfg(unix)]
impl crossterm::Command for SetScrollRegion {
    fn write_ansi(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        write!(f, "\x1b[{};{}r", self.0, self.1)
    }

    #[cfg(windows)]
    fn execute_winapi(&self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(unix)]
pub struct ResetScrollRegion;

#[cfg(unix)]
impl crossterm::Command for ResetScrollRegion {
    fn write_ansi(&self, f: &mut impl std::fmt::Write) -> std::fmt::Result {
        f.write_str("\x1b[r")
    }

    #[cfg(windows)]
    fn execute_winapi(&self) -> std::io::Result<()> {
        Ok(())
    }
}

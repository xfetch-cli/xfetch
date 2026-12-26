//! Unix terminal size lookup with a direct ioctl fast path.
//!
//! `crossterm::terminal::size()` falls back to spawning `tput cols` and
//! `tput lines` when no `/dev/tty` and no standard descriptor is a terminal.
//! That costs several milliseconds per render in pipes, redirects and
//! benchmark harnesses; probing the standard descriptors and `/dev/tty`
//! directly returns the same size without any subprocess.

pub fn size() -> Option<(u16, u16)> {
    for fd in [libc::STDOUT_FILENO, libc::STDERR_FILENO, libc::STDIN_FILENO] {
        if let Some(size) = winsize(fd) {
            return Some(size);
        }
    }
    use std::os::fd::AsRawFd;
    let file = std::fs::File::open("/dev/tty").ok()?;
    winsize(file.as_raw_fd())
}

fn winsize(fd: i32) -> Option<(u16, u16)> {
    let mut size = libc::winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: `fd` is a standard descriptor or an open `File`, and `size` is
    // a valid writable `winsize` for the duration of the ioctl.
    let result = unsafe { libc::ioctl(fd, libc::TIOCGWINSZ, &mut size) };
    (result == 0 && size.ws_col > 0 && size.ws_row > 0).then_some((size.ws_col, size.ws_row))
}

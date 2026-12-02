//! PID files with a process identity check.
//!
//! A PID alone is not enough to stop a daemon: the number can be reused by an
//! unrelated process after a crash. The file stores `pid start_time`; `stop`
//! only signals the process when both still match a running `xfetch`. Legacy
//! files with only the PID are accepted after the executable name check.

use std::fs;
use std::path::Path;
use sysinfo::{Pid, ProcessesToUpdate, System};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PidIdentity {
    pub pid: i32,
    pub start_time: Option<u64>,
}

/// Reads a PID file. Returns `None` when it is missing or malformed.
pub fn read(path: &Path) -> Option<PidIdentity> {
    let content = fs::read_to_string(path).ok()?;
    parse(&content)
}

fn parse(content: &str) -> Option<PidIdentity> {
    let mut parts = content.split_whitespace();
    let pid = parts.next()?.parse::<i32>().ok()?;
    if pid <= 0 {
        return None;
    }
    let start_time = parts.next().and_then(|value| value.parse::<u64>().ok());
    Some(PidIdentity { pid, start_time })
}

/// Writes the process identity atomically.
pub fn write(path: &Path, pid: i32) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let start_time = process_identity(pid).map(|(_, start)| start);
    let text = match start_time {
        Some(start) => format!("{pid} {start}"),
        None => pid.to_string(),
    };
    let _ = crate::atomic_fs::write_atomic(path, text.as_bytes());
}

pub fn remove(path: &Path) {
    let _ = fs::remove_file(path);
}

/// True when the PID still belongs to a running `xfetch` process. When the
/// file records a start time, it must match as well.
pub fn matches(identity: &PidIdentity) -> bool {
    let Some((name, start_time)) = process_identity(identity.pid) else {
        return false;
    };
    let name_matches = name == "xfetch" || name == "xfetch.exe";
    name_matches
        && identity
            .start_time
            .is_none_or(|expected| expected == start_time)
}

fn process_identity(pid: i32) -> Option<(String, u64)> {
    if pid <= 0 {
        return None;
    }
    let pid = Pid::from_u32(pid as u32);
    let mut system = System::new().ok()?;
    system.refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
    let process = system.process(pid)?;
    let name = process.name().to_string_lossy().to_string();
    Some((name, process.start_time()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_legacy_and_new_pid_files() {
        assert_eq!(
            parse("123"),
            Some(PidIdentity {
                pid: 123,
                start_time: None
            })
        );
        assert_eq!(
            parse("123 456\n"),
            Some(PidIdentity {
                pid: 123,
                start_time: Some(456)
            })
        );
        assert_eq!(parse("not-a-pid"), None);
        assert_eq!(parse("-1"), None);
    }

    #[test]
    fn rejects_missing_processes() {
        assert!(!matches(&PidIdentity {
            pid: i32::MAX,
            start_time: Some(1)
        }));
    }
}

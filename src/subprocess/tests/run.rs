use super::super::*;
use std::time::{Duration, Instant};

// Cmd timeout kills hanging command.
#[test]
fn test_cmd_timeout_kills_hanging_command() {
    #[cfg(unix)]
    let (cmd, args) = ("sleep", &["10"]);
    // Windows `timeout.exe` exits immediately when stdin is redirected;
    // `ping -n 10` genuinely hangs for ~9 s without needing stdin.
    #[cfg(windows)]
    let (cmd, args) = ("ping", &["-n", "10", "127.0.0.1"]);

    let start = Instant::now();
    let result = run_cmd_with_timeout(cmd, args, Duration::from_secs(1));
    assert!(result.is_none(), "hanging command should time out");
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "timeout must not wait for the full hang"
    );
}

// Cmd missing binary fails fast.
#[test]
fn test_cmd_missing_binary_fails_fast() {
    let start = Instant::now();
    let result = run_cmd_with_timeout(
        "nonexistent_cmd_xyz",
        &["--version"],
        Duration::from_secs(2),
    );
    assert!(result.is_none());
    assert!(start.elapsed() < Duration::from_secs(1));
}

// Cmd fast command succeeds.
#[test]
fn test_cmd_fast_command_succeeds() {
    #[cfg(unix)]
    let (cmd, args) = ("true", &[] as &[&str]);
    #[cfg(windows)]
    let (cmd, args) = ("cmd", &["/c", "exit 0"]);

    let output = run_cmd_with_timeout(cmd, args, Duration::from_secs(5));
    assert!(output.is_some());
    assert!(output.unwrap().status.success());
}

#[cfg(windows)]
// Grandchild holding pipe does not hang.
#[test]
fn test_grandchild_holding_pipe_does_not_hang() {
    let start = Instant::now();
    // `cmd /c start /b` spawns a grandchild (ping, ~15 s) that inherits
    // the stdout pipe while the direct child exits immediately. The pipe
    // never reaches EOF, so this must return via the bounded drain
    // instead of hanging forever.
    let result = run_cmd_with_timeout(
        "cmd",
        &["/c", "start", "/b", "ping", "-n", "15", "127.0.0.1"],
        Duration::from_secs(5),
    );
    assert!(
        start.elapsed() < Duration::from_secs(8),
        "must not hang when a grandchild holds the pipe"
    );
    assert!(result.is_none(), "unread EOF should yield None");
}

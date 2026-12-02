use super::*;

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

#[cfg(windows)]
// Stdin data is written.
#[test]
fn test_stdin_data_is_written() {
    // `findstr` reads stdin and echoes lines; verify the payload arrives.
    let output = run_cmd_with_stdin_timeout(
        Path::new("findstr"),
        &["hola"],
        Some(b"hola mundo\n"),
        Some(Duration::from_secs(5)),
    );
    assert!(output.is_some());
    let out = output.unwrap();
    assert!(out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("hola mundo"),
        "stdin payload should reach the child"
    );
}

#[cfg(windows)]
// Stdin no timeout still drains.
#[test]
fn test_stdin_no_timeout_still_drains() {
    // With timeout None a fast command still completes and the bounded
    // drain applies after exit.
    let output = run_cmd_with_stdin_timeout(Path::new("cmd"), &["/c", "echo ok"], Some(b""), None);
    assert!(output.is_some());
    assert!(output.unwrap().status.success());
}

#[cfg(unix)]
// Is windows mount.
#[test]
fn test_is_windows_mount() {
    assert!(is_windows_mount(Path::new("/mnt/c/Users")));
    assert!(is_windows_mount(Path::new("/mnt/d")));
    assert!(!is_windows_mount(Path::new("/mnt/data")));
    assert!(!is_windows_mount(Path::new("/usr/bin")));
    assert!(!is_windows_mount(Path::new("/")));
}

#[cfg(unix)]
// Binary reachable.
#[test]
fn test_binary_reachable() {
    assert!(binary_reachable("sh"), "sh should be reachable");
    assert!(
        !binary_reachable("definitely_not_a_binary_xyz_123"),
        "missing binaries should fail the pre-check"
    );
}

// Guest timeout defaults and disables.
#[test]
fn test_guest_timeout_defaults_and_disables() {
    assert_eq!(
        guest_timeout(None),
        Some(Duration::from_secs(DEFAULT_GUEST_TIMEOUT_SECS))
    );
    assert_eq!(guest_timeout(Some(0)), None);
    assert_eq!(guest_timeout(Some(5)), Some(Duration::from_secs(5)));
}

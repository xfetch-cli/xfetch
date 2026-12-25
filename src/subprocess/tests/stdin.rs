#[cfg(windows)]
use super::super::*;
#[cfg(windows)]
use std::path::Path;
#[cfg(windows)]
use std::time::Duration;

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

use super::*;

// Parses legacy and new pid files.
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

// Rejects missing processes.
#[test]
fn rejects_missing_processes() {
    assert!(!matches(&PidIdentity {
        pid: i32::MAX,
        start_time: Some(1)
    }));
}

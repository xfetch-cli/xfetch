use super::*;

// Captured output is per-thread and the scope is always restored.
#[test]
fn capture_output_is_thread_local() {
    let handles: Vec<_> = (0..4)
        .map(|index| {
            std::thread::spawn(move || {
                let (_, logs) = capture_output(|| {
                    info(format!("job-{index}"));
                    warn(format!("warn-{index}"));
                });
                assert!(!capture_active());
                logs
            })
        })
        .collect();
    for (index, handle) in handles.into_iter().enumerate() {
        let logs = handle.join().expect("thread");
        assert_eq!(logs.len(), 2);
        assert!(!logs[0].stderr);
        assert!(logs[0].text.contains(&format!("job-{index}")));
        assert!(logs[1].stderr);
        assert!(logs[1].text.contains(&format!("warn-{index}")));
    }
    assert!(!capture_active());
}

// A panic inside a captured job does not leak the capture buffer.
#[test]
fn capture_output_restores_after_panic() {
    let result = std::panic::catch_unwind(|| {
        capture_output(|| panic!("boom"));
    });
    assert!(result.is_err());
    assert!(!capture_active());
}

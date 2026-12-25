use super::parallel::run_parallel_jobs;
use super::retry::is_transient_error;
use std::sync::atomic::{AtomicUsize, Ordering};

// Parallel source jobs overlap, keep catalog order and isolate failures.
#[test]
fn parallel_jobs_run_concurrently_and_preserve_order() {
    let items = vec![0usize, 1, 2, 3, 4, 5];
    let active = AtomicUsize::new(0);
    let peak = AtomicUsize::new(0);
    let results = run_parallel_jobs(&items, 3, |_, &item| {
        let now = active.fetch_add(1, Ordering::SeqCst) + 1;
        peak.fetch_max(now, Ordering::SeqCst);
        std::thread::sleep(std::time::Duration::from_millis(25));
        active.fetch_sub(1, Ordering::SeqCst);
        if item == 2 {
            Err(format!("failed {}", item))
        } else {
            Ok(item * 10)
        }
    });

    assert!(peak.load(Ordering::SeqCst) >= 2, "jobs did not overlap");
    assert_eq!(
        results,
        vec![
            (0, Ok(0)),
            (1, Ok(10)),
            (2, Err("failed 2".to_string())),
            (3, Ok(30)),
            (4, Ok(40)),
            (5, Ok(50)),
        ]
    );
}

// Network-like source failures are retried; compile errors are not.
#[test]
fn classifies_transient_source_errors() {
    assert!(is_transient_error("Failed to clone plugin repository"));
    assert!(is_transient_error(
        "Failed to fetch 'https://example.com': HTTP 500"
    ));
    assert!(!is_transient_error("Cargo build failed"));
    assert!(!is_transient_error("No Cargo.toml found"));
}

use super::super::all::run_parallel_jobs;

// Parallel jobs run concurrently, keep catalog order and stay isolated.
#[test]
fn parallel_jobs_run_concurrently_and_preserve_order() {
    use std::sync::atomic::{AtomicUsize, Ordering};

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

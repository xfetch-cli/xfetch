use std::time::Duration;

pub(super) fn lines(total: Duration, parallel: Option<Duration>) -> Vec<String> {
    vec![
        format!(
            "  Parallel (probes):           {:>6}.{:03}s",
            parallel.unwrap().as_secs(),
            parallel.unwrap().subsec_millis()
        ),
        format!(
            "  Total:                     {:>6}.{:03}s",
            total.as_secs(),
            total.subsec_millis()
        ),
    ]
}

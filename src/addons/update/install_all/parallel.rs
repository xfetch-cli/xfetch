use super::job::SOURCE_JOB_LIMIT;

pub(super) fn source_worker_limit() -> usize {
    std::thread::available_parallelism()
        .map(|count| count.get())
        .unwrap_or(2)
        .clamp(1, SOURCE_JOB_LIMIT)
}

pub(super) fn run_parallel_jobs<T, R>(
    items: &[T],
    workers: usize,
    f: impl Fn(usize, &T) -> R + Sync,
) -> Vec<(usize, R)>
where
    T: Sync,
    R: Send,
{
    use std::sync::atomic::{AtomicUsize, Ordering};

    if items.is_empty() {
        return Vec::new();
    }
    let worker_count = workers.max(1).min(items.len());
    let next = AtomicUsize::new(0);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::scope(|scope| {
        for _ in 0..worker_count {
            let tx = tx.clone();
            let next = &next;
            let f = &f;
            scope.spawn(move || {
                loop {
                    let position = next.fetch_add(1, Ordering::Relaxed);
                    if position >= items.len() {
                        break;
                    }
                    let result = f(position, &items[position]);
                    if tx.send((position, result)).is_err() {
                        break;
                    }
                }
            });
        }
        drop(tx);
    });
    let mut collected = Vec::with_capacity(items.len());
    while let Ok(item) = rx.recv() {
        collected.push(item);
    }
    collected.sort_by_key(|(position, _)| *position);
    collected
}

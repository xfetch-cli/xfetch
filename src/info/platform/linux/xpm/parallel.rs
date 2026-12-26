//! Small-order parallel map used by package database scans.
//!
//! File reads and stats across hundreds of package entries dominate cold
//! package probes; splitting them across a bounded number of scoped threads
//! keeps the result order and avoids thread overhead for small databases.

const PARALLEL_THRESHOLD: usize = 128;
const MAX_WORKERS: usize = 8;

pub(super) fn map<T, R>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R>
where
    T: Sync,
    R: Send,
{
    if items.len() < PARALLEL_THRESHOLD {
        return items.iter().map(f).collect();
    }
    let workers = std::thread::available_parallelism()
        .map(|count| count.get())
        .unwrap_or(1)
        .min(MAX_WORKERS)
        .min(items.len());
    if workers <= 1 {
        return items.iter().map(f).collect();
    }
    let chunk = items.len().div_ceil(workers);
    std::thread::scope(|scope| {
        let handles: Vec<_> = items
            .chunks(chunk)
            .map(|chunk| {
                let f = &f;
                scope.spawn(move || chunk.iter().map(f).collect::<Vec<R>>())
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| {
                handle
                    .join()
                    .unwrap_or_else(|err| std::panic::resume_unwind(err))
            })
            .collect()
    })
}

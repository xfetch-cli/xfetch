use std::thread;
use std::time::Duration;

use crate::info::platform::shared::packages::{
    count_winget_output, format_package_count, run_package_check_stdout,
};

use super::scoop::scoop_breakdown;

const WINGET_CMD: &str = "winget";
/// `winget list` can be slow on first runs (source agreement/update).
const WINGET_TIMEOUT: Duration = Duration::from_secs(20);

/// Only the `winget` source counts: `winget list` also reports every app
/// registered in the registry (ARP/MSIX), which were not installed via
/// winget. Chocolatey is handled by a plugin, not here.
const WINGET_ARGS: &[&str] = &[
    "list",
    "--source",
    "winget",
    "--disable-interactivity",
    "--accept-source-agreements",
];

fn winget_breakdown() -> Option<(String, String)> {
    let out = run_package_check_stdout(WINGET_CMD, WINGET_ARGS, WINGET_TIMEOUT)?;
    let count = count_winget_output(&out);
    Some((
        WINGET_CMD.to_string(),
        format_package_count(count, WINGET_CMD),
    ))
}

/// Detects Scoop (filesystem fast path, `scoop list` fallback) and winget
/// (`winget list` subprocess) concurrently.
pub fn get_packages_breakdown() -> Vec<(String, String)> {
    thread::scope(|s| {
        let scoop_h = s.spawn(scoop_breakdown);
        let winget_h = s.spawn(winget_breakdown);
        [scoop_h, winget_h]
            .into_iter()
            .filter_map(|h| h.join().ok()?)
            .collect()
    })
}

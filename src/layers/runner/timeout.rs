use std::path::Path;
use std::time::Duration;

use crate::addons::runtime;

pub(super) fn native_timeout(path: &Path) -> Option<Duration> {
    let default = Some(Duration::from_secs(
        crate::subprocess::DEFAULT_GUEST_TIMEOUT_SECS,
    ));
    if runtime::is_guest_artifact(path) {
        return runtime::describe_artifact(path)
            .ok()
            .flatten()
            .and_then(|described| described.info)
            .map(|info| Duration::from_millis(info.timeout_ms))
            .or(default);
    }
    default
}

/// Wasm hooks keep their manifest `timeout_ms`; `timeout_secs` is the native
/// safety cap only.
pub(super) fn hook_timeout(path: &Path, timeout_secs: Option<u64>) -> Option<Duration> {
    if runtime::is_guest_artifact(path) {
        None
    } else {
        crate::subprocess::guest_timeout(timeout_secs)
    }
}

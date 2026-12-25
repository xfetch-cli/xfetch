use std::time::Duration;

/// Default safety cap for native plugin, effect and extension processes when
/// the config omits `timeout_secs`, matching the wasm manifest default. An
/// uncooperative guest should never hang the whole fetch.
pub const DEFAULT_GUEST_TIMEOUT_SECS: u64 = 30;

/// Resolves a configured `timeout_secs` into the deadline for a native guest:
/// unset uses [`DEFAULT_GUEST_TIMEOUT_SECS`], `0` disables the cap. Wasm
/// guests keep the raw value so an absent setting still lets the manifest's
/// own `timeout_ms` apply.
pub fn guest_timeout(timeout_secs: Option<u64>) -> Option<Duration> {
    match timeout_secs {
        Some(0) => None,
        Some(secs) => Some(Duration::from_secs(secs)),
        None => Some(Duration::from_secs(DEFAULT_GUEST_TIMEOUT_SECS)),
    }
}

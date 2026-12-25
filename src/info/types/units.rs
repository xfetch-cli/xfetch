#[cfg(not(target_os = "windows"))]
use sinf::system::CpuRefreshKind;
use sinf::system::{MemoryRefreshKind, RefreshKind};

const BYTES_PER_GIB: f64 = 1024.0 * 1024.0 * 1024.0;

pub(crate) fn unknown() -> String {
    "Unknown".to_string()
}

pub(crate) fn b_to_gib(bytes: u64) -> f64 {
    bytes as f64 / BYTES_PER_GIB
}

/// Refresh policy for the shared `System`. On Windows the CPU values are
/// probed natively (`platform/windows/cpu.rs`) and sinf's CPU refresh
/// opens PDH counters (~270 ms) whenever a `CpuRefreshKind` is requested,
/// even with all its flags off — so the CPU refresh is omitted entirely
/// there. Other platforms keep the full refresh.
pub(crate) fn system_refresh_kind() -> RefreshKind {
    #[cfg(target_os = "windows")]
    {
        RefreshKind::nothing().with_memory(MemoryRefreshKind::everything())
    }
    #[cfg(not(target_os = "windows"))]
    {
        RefreshKind::nothing()
            .with_cpu(CpuRefreshKind::everything())
            .with_memory(MemoryRefreshKind::everything())
    }
}

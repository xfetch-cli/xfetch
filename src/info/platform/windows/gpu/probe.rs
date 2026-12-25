use crate::info::platform::shared::UNKNOWN_GPU;

use super::display::display_adapters;
use super::powershell::powershell_gpus;

/// GPU names via `EnumDisplayDevicesW` (~1 ms). The enumeration repeats the
/// adapter name for every monitor entry, hence the dedupe; `wmic` and the
/// PowerShell/CIM fallback cost hundreds of milliseconds and `wmic` is absent
/// from Windows 11 24H2+.
pub fn get_gpu_info() -> Vec<String> {
    let mut gpus = display_adapters();
    if gpus.is_empty() {
        gpus = powershell_gpus();
    }
    if gpus.is_empty() {
        vec![UNKNOWN_GPU.to_string()]
    } else {
        gpus
    }
}

use windows_sys::Win32::System::Threading::{ALL_PROCESSOR_GROUPS, GetActiveProcessorCount};

use super::clock::current_mhz;
use super::registry::{BRAND_VALUE, CPU_KEY, FREQ_VALUE, reg_dword, reg_string};

pub fn get_cpu_info() -> String {
    let cores = unsafe { GetActiveProcessorCount(ALL_PROCESSOR_GROUPS) } as usize;
    let cores = if cores == 0 {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
    } else {
        cores
    };
    let brand = reg_string(CPU_KEY, BRAND_VALUE).unwrap_or_else(crate::info::unknown);
    let mhz = current_mhz(cores)
        .or_else(|| reg_dword(CPU_KEY, FREQ_VALUE))
        .unwrap_or(0);
    format!("{} ({}) @ {:.2} GHz", brand, cores, mhz as f64 / 1000.0)
}

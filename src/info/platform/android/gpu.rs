//! Android GPU discovery.
//!
//! There is no `lspci`; read the model from the vendor sysfs node or, failing
//! that, the SoC/EGL system properties, then fall back to the Linux probe.

use std::time::Duration;

use crate::info::platform::shared::commands::run_cmd_with_timeout;

const CMD_TIMEOUT: Duration = Duration::from_secs(10);

pub fn get_gpu_info() -> Vec<String> {
    if let Some(gpu) = android_gpu() {
        return vec![gpu];
    }
    crate::info::platform::linux::gpu::get_gpu_info()
}

fn android_gpu() -> Option<String> {
    for path in [
        "/sys/class/kgsl/kgsl-3d0/gpu_model",
        "/sys/class/misc/mali0/device/gpuinfo",
    ] {
        if let Ok(value) = std::fs::read_to_string(path) {
            let value = value.trim().to_string();
            if !value.is_empty() {
                return Some(value);
            }
        }
    }
    for prop in ["ro.soc.model", "ro.board.platform", "ro.hardware.egl"] {
        if let Some(output) = run_cmd_with_timeout("getprop", &[prop], CMD_TIMEOUT) {
            let value = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !value.is_empty() {
                return Some(value);
            }
        }
    }
    None
}

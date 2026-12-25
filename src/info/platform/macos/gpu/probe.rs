use std::time::Duration;

use sinf::gpu::Gpus;

use crate::info::platform::shared::{UNKNOWN_GPU, commands::run_cmd_with_timeout};

/// Fallback used only if the native IOKit probe returns no GPU.
const SYSTEM_PROFILER_TIMEOUT: Duration = Duration::from_secs(30);
const SYSTEM_PROFILER_CMD: &str = "system_profiler";
const CHIPSET_MODEL: &str = "Chipset Model:";

pub fn get_gpu_info() -> Vec<String> {
    let mut gpus = Vec::new();
    if let Ok(list) = Gpus::new_with_refreshed_list() {
        for gpu in &list {
            let model = gpu
                .model()
                .filter(|model| !model.trim().is_empty())
                .or_else(|| gpu.vendor().filter(|vendor| !vendor.trim().is_empty()));
            if let Some(model) = model {
                let model = model.trim();
                if !gpus.iter().any(|existing| existing == model) {
                    gpus.push(model.to_string());
                }
            }
        }
    }
    if gpus.is_empty() {
        gpus = system_profiler_gpus();
    }
    if gpus.is_empty() {
        vec![UNKNOWN_GPU.to_string()]
    } else {
        gpus
    }
}

fn system_profiler_gpus() -> Vec<String> {
    let mut gpus = Vec::new();
    if let Some(output) = run_cmd_with_timeout(
        SYSTEM_PROFILER_CMD,
        &["SPDisplaysDataType"],
        SYSTEM_PROFILER_TIMEOUT,
    ) {
        let out = String::from_utf8_lossy(&output.stdout);
        for line in out.lines() {
            if line.trim().starts_with(CHIPSET_MODEL) {
                gpus.push(line.trim().replace(CHIPSET_MODEL, "").trim().to_string());
            }
        }
    }
    gpus
}

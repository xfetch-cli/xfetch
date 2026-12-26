use std::time::Duration;

use sinf::gpu::Gpus;

use crate::info::platform::shared::{UNKNOWN_GPU, commands::run_cmd_with_timeout};

const CMD_TIMEOUT: Duration = Duration::from_secs(10);
const LSPCI_CMD: &str = "lspci";
const GPU_CLASS_VGA: &str = "VGA";
const GPU_CLASS_3D: &str = "3D";
const GPU_CLASS_DISPLAY: &str = "Display";

pub fn get_gpu_info() -> Vec<String> {
    let mut gpus = sinf_gpus();
    if gpus.is_empty() {
        gpus = lspci_gpus();
    }
    if gpus.is_empty() {
        vec![UNKNOWN_GPU.to_string()]
    } else {
        gpus
    }
}

fn sinf_gpus() -> Vec<String> {
    let mut gpus = Vec::new();
    if let Ok(list) = Gpus::new_with_refreshed_names() {
        for gpu in &list {
            let model = gpu
                .model()
                .filter(|model| !model.trim().is_empty())
                .or_else(|| gpu.vendor().filter(|vendor| !vendor.trim().is_empty()));
            if let Some(model) = model {
                gpus.push(model.trim().to_string());
            }
        }
    }
    gpus
}

fn lspci_gpus() -> Vec<String> {
    let mut gpus = Vec::new();
    if let Some(output) = run_cmd_with_timeout(LSPCI_CMD, &["-mm"], CMD_TIMEOUT) {
        let out = String::from_utf8_lossy(&output.stdout);
        for line in out.lines() {
            if line.contains(GPU_CLASS_VGA)
                || line.contains(GPU_CLASS_3D)
                || line.contains(GPU_CLASS_DISPLAY)
            {
                let parts: Vec<&str> = line.split('"').collect();
                if parts.len() > 5 {
                    gpus.push(parts[5].to_string());
                }
            }
        }
    }
    gpus
}

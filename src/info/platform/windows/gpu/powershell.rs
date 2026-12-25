use std::time::Duration;

use crate::info::platform::shared::commands::run_cmd_with_timeout;

const CMD_TIMEOUT: Duration = Duration::from_secs(10);

const POWERSHELL_CMD: &str = "powershell";
/// `-NoProfile` keeps the user's profile script out of the probe output;
/// `-NonInteractive` forbids prompts. `[Console]::OutputEncoding=UTF8` fixes
/// the OEM codepage PowerShell 5.1 uses for redirected output.
const GPU_PS_SCRIPT: &str = "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Get-CimInstance Win32_VideoController | Select-Object -ExpandProperty Name";

pub(super) fn powershell_gpus() -> Vec<String> {
    run_cmd_with_timeout(
        POWERSHELL_CMD,
        &["-NoProfile", "-NonInteractive", "-Command", GPU_PS_SCRIPT],
        CMD_TIMEOUT,
    )
    .filter(|o| o.status.success())
    .map(|o| parse_gpu_names(&String::from_utf8_lossy(&o.stdout)))
    .unwrap_or_default()
}

pub(super) fn parse_gpu_names(output: &str) -> Vec<String> {
    let mut gpus = Vec::new();
    for line in output.lines() {
        let name = line.trim().trim_matches('\0');
        if !name.is_empty() && !gpus.contains(&name.to_string()) {
            gpus.push(name.to_string());
        }
    }
    gpus
}

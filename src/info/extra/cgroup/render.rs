use super::super::util::{human_bytes, sanitize};
use sinf::system::{CGroupDetails, MemoryPressure, Pressure};

pub(super) fn format_details(details: &CGroupDetails) -> String {
    let mut parts = vec![format!("v{}", details.version), sanitize(&details.path)];
    if !details.controllers.is_empty() {
        parts.push(sanitize(&details.controllers.join(",")));
    }
    if let Some(memory) = details.memory {
        parts.push(format_memory(memory));
    }
    if let Some(cpu) = details.cpu {
        parts.push(format_cpu(cpu));
    }
    if let Some(pids) = details.pids {
        let mut values = Vec::new();
        if let Some(current) = pids.current {
            values.push(current.to_string());
        }
        if let Some(max) = pids.max {
            values.push(format!("max {max}"));
        }
        if !values.is_empty() {
            parts.push(format!("pids {}", values.join("/")));
        }
    }
    if let Some(io) = details.io {
        let mut values = Vec::new();
        if let Some(read) = io.read_bytes {
            values.push(format!("r {}", human_bytes(read)));
        }
        if let Some(write) = io.write_bytes {
            values.push(format!("w {}", human_bytes(write)));
        }
        if !values.is_empty() {
            parts.push(format!("io {}", values.join(" ")));
        }
    }
    if let Some(pressure) = format_pressure(&details.pressure) {
        parts.push(pressure);
    }
    parts.join(" · ")
}

fn format_memory(memory: sinf::system::CGroupMemory) -> String {
    let usage = memory.usage_bytes.map(human_bytes);
    let limit = memory.limit_bytes.map(human_bytes);
    match (usage, limit) {
        (Some(usage), Some(limit)) => format!("memory {usage} / {limit}"),
        (Some(usage), None) => format!("memory {usage}"),
        (None, Some(limit)) => format!("memory limit {limit}"),
        (None, None) => "memory N/A".to_string(),
    }
}

fn format_cpu(cpu: sinf::system::CGroupCpu) -> String {
    match (cpu.max_quota_micros, cpu.period_micros) {
        (Some(quota), Some(period)) if period > 0 => {
            let cores = quota as f64 / period as f64;
            format!("cpu {cores:.2} cores")
        }
        _ => match cpu.usage_micros {
            Some(usage) => format!("cpu {:.2} s", usage as f64 / 1_000_000.0),
            None => "cpu N/A".to_string(),
        },
    }
}

pub(super) fn format_pressure(pressure: &MemoryPressure) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(value) = pressure.cpu.and_then(format_one_pressure) {
        parts.push(format!("cpu {value}"));
    }
    if let Some(value) = pressure.memory.and_then(format_one_pressure) {
        parts.push(format!("mem {value}"));
    }
    if let Some(value) = pressure.io.and_then(format_one_pressure) {
        parts.push(format!("io {value}"));
    }
    (!parts.is_empty()).then(|| format!("psi {}", parts.join(", ")))
}

fn format_one_pressure(pressure: Pressure) -> Option<String> {
    if pressure.avg10 == 0.0 && pressure.avg60 == 0.0 && pressure.avg300 == 0.0 {
        return None;
    }
    Some(format!(
        "{:.1}/{:.1}/{:.1}%",
        pressure.avg10, pressure.avg60, pressure.avg300
    ))
}

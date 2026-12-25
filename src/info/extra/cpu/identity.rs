use super::super::util::opt;
use sinf::system::CpuDetails;

pub(super) fn format_temperature(details: &CpuDetails) -> String {
    details
        .temperature_celsius
        .filter(|value| value.is_finite())
        .map(|value| format!("{value:.1} °C"))
        .unwrap_or_else(|| "N/A".to_string())
}

pub(super) fn format_power(details: &CpuDetails) -> String {
    details
        .power_watts
        .filter(|value| value.is_finite() && *value >= 0.0)
        .map(|value| format!("{value:.1} W"))
        .unwrap_or_else(|| "N/A".to_string())
}

pub(super) fn format_vendor(details: &CpuDetails) -> String {
    let Some(vendor) = opt(details.vendor_id.as_deref()) else {
        return "N/A".to_string();
    };
    let mut parts = vec![vendor];
    let mut ids = Vec::new();
    if let Some(family) = details.family {
        ids.push(format!("family {family}"));
    }
    if let Some(model) = details.model {
        ids.push(format!("model {model}"));
    }
    if let Some(stepping) = details.stepping {
        ids.push(format!("stepping {stepping}"));
    }
    if !ids.is_empty() {
        parts.push(format!("({})", ids.join(", ")));
    }
    parts.join(" ")
}

pub(super) fn format_microcode(details: &CpuDetails) -> String {
    opt(details.microcode.as_deref()).unwrap_or_else(|| "N/A".to_string())
}

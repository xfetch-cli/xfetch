use super::super::util::{join_limited, opt, sanitize};
use sinf::hardware::{PowerSupply, PowerSupplyKind};

pub(crate) fn format_supplies(supplies: &[PowerSupply]) -> String {
    let items: Vec<String> = supplies.iter().map(format_supply).collect();
    if items.is_empty() {
        "N/A".to_string()
    } else {
        join_limited(items, 4)
    }
}

pub(super) fn format_supply(supply: &PowerSupply) -> String {
    let mut parts = vec![format_supply_name(supply)];
    if let Some(capacity) = supply.capacity.filter(|value| value.is_finite()) {
        parts.push(format!("{capacity:.0}%"));
    }
    if let Some(status) = opt(supply.status.as_deref()) {
        parts.push(status);
    }
    if let Some(online) = supply.online {
        parts.push(if online { "online" } else { "offline" }.to_string());
    }
    if let Some(health) = opt(supply.health.as_deref()) {
        parts.push(format!("health {health}"));
    }
    if let Some(cycles) = supply.cycle_count {
        parts.push(format!("{cycles} cycles"));
    }
    if let Some(temp) = supply.temperature_celsius.filter(|value| value.is_finite()) {
        parts.push(format!("{temp:.1} °C"));
    }
    if let (Some(now), Some(full)) = (supply.energy_now, supply.energy_full)
        && full > 0
    {
        parts.push(format!(
            "{:.1}/{:.1} Wh",
            now as f64 / 1_000_000.0,
            full as f64 / 1_000_000.0
        ));
    }
    parts.join(" · ")
}

fn format_supply_name(supply: &PowerSupply) -> String {
    let kind = match &supply.kind {
        PowerSupplyKind::Battery => "battery",
        PowerSupplyKind::Ups => "ups",
        PowerSupplyKind::Mains => "mains",
        PowerSupplyKind::Usb => "usb",
        PowerSupplyKind::Wireless => "wireless",
        PowerSupplyKind::Unknown => "unknown",
        PowerSupplyKind::Other(value) => {
            return format!("{} ({})", sanitize(&supply.name), sanitize(value));
        }
    };
    format!("{} ({kind})", sanitize(&supply.name))
}

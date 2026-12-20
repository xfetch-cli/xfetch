//! Power-supply inventory formatting (batteries, UPS, mains, USB, wireless).

use super::util::{join_limited, opt, sanitize};
use sinf::hardware::{PowerSupply, PowerSupplyKind};

pub(crate) fn format_supplies(supplies: &[PowerSupply]) -> String {
    let items: Vec<String> = supplies.iter().map(format_supply).collect();
    if items.is_empty() {
        "N/A".to_string()
    } else {
        join_limited(items, 4)
    }
}

fn format_supply(supply: &PowerSupply) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_power_supply() {
        let supply = PowerSupply {
            name: "BAT0".to_string(),
            kind: PowerSupplyKind::Battery,
            status: Some("Charging".to_string()),
            online: Some(true),
            present: Some(true),
            capacity: Some(85.0),
            capacity_level: None,
            energy_now: Some(50_000_000),
            energy_full: Some(100_000_000),
            energy_design: None,
            charge_now: None,
            charge_full: None,
            charge_design: None,
            power_draw: None,
            voltage: None,
            current: None,
            time_to_empty_seconds: None,
            time_to_full_seconds: None,
            cycle_count: Some(12),
            health: Some("Good".to_string()),
            manufacturer: None,
            model: None,
            serial: None,
            technology: None,
            scope: None,
            temperature_celsius: Some(31.0),
        };
        assert_eq!(
            format_supply(&supply),
            "BAT0 (battery) · 85% · Charging · online · health Good · 12 cycles · 31.0 °C · 50.0/100.0 Wh"
        );
    }
}

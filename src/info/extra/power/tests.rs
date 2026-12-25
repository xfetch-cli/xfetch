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

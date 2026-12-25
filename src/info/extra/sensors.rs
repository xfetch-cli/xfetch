//! Hardware sensors from the sinf hardware inventory.

use super::util::{join_limited, sanitize};
use sinf::hardware::{Sensor, SensorKind};

pub(crate) fn format_sensors(sensors: &[Sensor]) -> String {
    let items: Vec<String> = sensors.iter().map(format_sensor).collect();
    if items.is_empty() {
        "N/A".to_string()
    } else {
        join_limited(items, 6)
    }
}

fn format_sensor(sensor: &Sensor) -> String {
    let mut parts = vec![
        sanitize(&sensor.device),
        sanitize(&sensor.label),
        format_value(sensor.kind, sensor.value),
    ];
    if sensor.alarm == Some(true) {
        parts.push("ALARM".to_string());
    }
    if let Some(min) = sensor.min.filter(|value| value.is_finite())
        && let Some(max) = sensor.max.filter(|value| value.is_finite())
    {
        parts.push(format!(
            "range {}..{}",
            format_value(sensor.kind, min),
            format_value(sensor.kind, max)
        ));
    }
    parts.join(" ")
}

fn format_value(kind: SensorKind, value: f32) -> String {
    if !value.is_finite() {
        return "N/A".to_string();
    }
    match kind {
        SensorKind::Temperature => format!("{value:.1} °C"),
        SensorKind::Fan => format!("{value:.0} RPM"),
        SensorKind::Voltage => format!("{value:.2} V"),
        SensorKind::Current => format!("{value:.2} A"),
        SensorKind::Power => format!("{value:.2} W"),
        SensorKind::Humidity => format!("{value:.0}%"),
        SensorKind::Pwm => format!("PWM {value:.0}"),
        SensorKind::Energy => format!("{value:.1} J"),
        SensorKind::Other => format!("{value:.2}"),
    }
}

#[cfg(test)]
mod tests;

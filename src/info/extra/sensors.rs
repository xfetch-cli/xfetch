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
mod tests {
    use super::*;

    #[test]
    fn formats_sensor_units_and_alarm() {
        let temp = Sensor {
            id: "temp1".to_string(),
            device: "coretemp".to_string(),
            label: "Package id 0".to_string(),
            kind: SensorKind::Temperature,
            value: 52.5,
            min: Some(20.0),
            max: Some(80.0),
            critical: Some(100.0),
            alarm: Some(true),
        };
        assert_eq!(
            format_sensor(&temp),
            "coretemp Package id 0 52.5 °C ALARM range 20.0 °C..80.0 °C"
        );
    }

    #[test]
    fn formats_fan_and_humidity() {
        let fan = Sensor {
            id: "fan1".to_string(),
            device: "dell_smm".to_string(),
            label: "fan1".to_string(),
            kind: SensorKind::Fan,
            value: 2400.0,
            min: None,
            max: None,
            critical: None,
            alarm: None,
        };
        assert_eq!(format_sensor(&fan), "dell_smm fan1 2400 RPM");
        assert_eq!(format_value(SensorKind::Humidity, 45.0), "45%");
    }
}

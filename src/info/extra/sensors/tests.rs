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

use std::collections::HashMap;

use super::{
    battery_fields, cpu_fields, datetime_fields, disk_fields, mem_fields, os_fields, uptime_fields,
};

/// Fields every module exposes: the module key and its current value.
pub(crate) fn base_fields(key: &str, value: &str) -> HashMap<String, String> {
    let mut fields = HashMap::new();
    fields.insert("key".to_string(), key.to_string());
    fields.insert("value".to_string(), value.to_string());
    fields
}

pub(crate) fn module_fields(key: &str, value: &str) -> HashMap<String, String> {
    match key {
        "cpu" => cpu_fields(value),
        "memory" | "swap" => mem_fields(value),
        "disk" => disk_fields(value),
        "os" => os_fields(value),
        "uptime" => uptime_fields(value),
        "battery" => battery_fields(value),
        "datetime" => datetime_fields(value),
        _ => HashMap::new(),
    }
}

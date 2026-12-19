use serde_json::Value;

pub(super) fn string_value(value: &Option<String>) -> Value {
    value
        .as_ref()
        .map(|value| Value::String(value.clone()))
        .unwrap_or(Value::Null)
}

pub(super) fn number_value<T: serde::Serialize>(value: Option<T>) -> Value {
    value
        .map(|value| serde_json::to_value(value).unwrap_or(Value::Null))
        .unwrap_or(Value::Null)
}

pub(super) fn number_option<T: ToString>(value: Option<T>) -> String {
    value.map(|value| value.to_string()).unwrap_or_default()
}

pub(super) fn list_text(value: &Option<Vec<String>>) -> String {
    value
        .as_ref()
        .map(|items| serde_json::to_string(items).unwrap_or_default())
        .unwrap_or_default()
}

pub(super) fn list_value(value: &Option<Vec<String>>) -> Value {
    value
        .as_ref()
        .map(|items| serde_json::to_value(items).unwrap_or(Value::Null))
        .unwrap_or(Value::Null)
}

pub(super) fn parse_optional_list(value: &str, label: &str) -> Result<Option<Vec<String>>, String> {
    if value.trim().is_empty() {
        return Ok(None);
    }
    let items: Vec<String> =
        serde_json::from_str(value).map_err(|_| format!("{label} must be a JSON string array"))?;
    if items.is_empty() {
        Ok(None)
    } else {
        Ok(Some(items))
    }
}

pub(super) fn bool_option_value(value: Option<bool>) -> Value {
    value.map(Value::Bool).unwrap_or(Value::Null)
}

pub(super) fn optional_string(value: &str) -> Option<String> {
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

pub(super) fn parse_optional_number<T>(value: &str, label: &str) -> Result<Option<T>, String>
where
    T: std::str::FromStr,
{
    if value.trim().is_empty() {
        return Ok(None);
    }
    value
        .trim()
        .parse::<T>()
        .map(Some)
        .map_err(|_| format!("{label} must be a number"))
}

pub(super) fn parse_bool(value: &str, label: &str) -> Result<bool, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "on" | "true" | "yes" | "1" => Ok(true),
        "off" | "false" | "no" | "0" => Ok(false),
        _ => Err(format!("{label} must be on or off")),
    }
}

pub(super) fn parse_tri_state(value: &str, label: &str) -> Result<Option<bool>, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "" | "auto" | "unset" => Ok(None),
        "on" | "true" | "yes" | "1" => Ok(Some(true)),
        "off" | "false" | "no" | "0" => Ok(Some(false)),
        _ => Err(format!("{label} must be auto, on or off")),
    }
}

pub(super) fn parse_string_list(value: &str, label: &str) -> Result<Vec<String>, String> {
    if value.trim().is_empty() {
        return Ok(Vec::new());
    }
    serde_json::from_str::<Vec<String>>(value)
        .map_err(|_| format!("{label} must be a JSON string array"))
}

pub(super) fn cycle_tri_state(value: Option<bool>, delta: isize) -> Option<bool> {
    let mut index = match value {
        None => 0,
        Some(true) => 1,
        Some(false) => 2,
    } as isize;
    index = (index + delta).rem_euclid(3);
    match index {
        0 => None,
        1 => Some(true),
        _ => Some(false),
    }
}

pub(super) fn cycle_choice(
    current: Option<String>,
    choices: &[&str],
    delta: isize,
) -> Option<String> {
    let len = choices.len() as isize;
    let index = current
        .as_deref()
        .and_then(|value| choices.iter().position(|choice| *choice == value));
    let next = match index {
        Some(index) => (index as isize + delta).rem_euclid(len) as usize,
        None if delta < 0 => (len - 1) as usize,
        None => 0,
    };
    Some(choices[next].to_string())
}

pub(super) fn on_off(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}

pub(super) fn tri_state(value: Option<bool>) -> &'static str {
    match value {
        None => "auto",
        Some(true) => "on",
        Some(false) => "off",
    }
}

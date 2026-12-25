use serde_json::Value;

pub(in crate::cli::tui::addons) fn json_option(value: &Option<Value>) -> String {
    value
        .as_ref()
        .and_then(|value| serde_json::to_string(value).ok())
        .unwrap_or_default()
}

pub(in crate::cli::tui::addons) fn number_option<T: ToString>(value: Option<T>) -> String {
    value.map(|value| value.to_string()).unwrap_or_default()
}

pub(in crate::cli::tui::addons) fn optional_string(value: &str) -> Option<String> {
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

pub(in crate::cli::tui::addons) fn parse_json_option(value: &str) -> Result<Option<Value>, String> {
    if value.trim().is_empty() {
        return Ok(None);
    }
    serde_json::from_str::<Value>(value)
        .map(Some)
        .map_err(|err| format!("args must be valid JSON: {err}"))
}

pub(in crate::cli::tui::addons) fn parse_number_option<T>(value: &str) -> Result<Option<T>, String>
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
        .map_err(|_| "value must be a number".to_string())
}

pub(in crate::cli::tui::addons) fn parse_bool(value: &str, label: &str) -> Result<bool, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "on" | "true" | "yes" | "1" => Ok(true),
        "off" | "false" | "no" | "0" => Ok(false),
        _ => Err(format!("{label} must be on or off")),
    }
}

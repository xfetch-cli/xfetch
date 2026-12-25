use serde_json::Value;

pub(in crate::cli::tui::fields::draft) fn string_value(value: &Option<String>) -> Value {
    value
        .as_ref()
        .map(|value| Value::String(value.clone()))
        .unwrap_or(Value::Null)
}

pub(in crate::cli::tui::fields::draft) fn number_value<T: serde::Serialize>(
    value: Option<T>,
) -> Value {
    value
        .map(|value| serde_json::to_value(value).unwrap_or(Value::Null))
        .unwrap_or(Value::Null)
}

pub(in crate::cli::tui::fields::draft) fn number_option<T: ToString>(value: Option<T>) -> String {
    value.map(|value| value.to_string()).unwrap_or_default()
}

pub(in crate::cli::tui::fields::draft) fn list_text(value: &Option<Vec<String>>) -> String {
    value
        .as_ref()
        .map(|items| serde_json::to_string(items).unwrap_or_default())
        .unwrap_or_default()
}

pub(in crate::cli::tui::fields::draft) fn list_value(value: &Option<Vec<String>>) -> Value {
    value
        .as_ref()
        .map(|items| serde_json::to_value(items).unwrap_or(Value::Null))
        .unwrap_or(Value::Null)
}

pub(in crate::cli::tui::fields::draft) fn bool_option_value(value: Option<bool>) -> Value {
    value.map(Value::Bool).unwrap_or(Value::Null)
}

pub(in crate::cli::tui::fields::draft) fn on_off(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}

pub(in crate::cli::tui::fields::draft) fn tri_state(value: Option<bool>) -> &'static str {
    match value {
        None => "auto",
        Some(true) => "on",
        Some(false) => "off",
    }
}

pub(in crate::cli::tui::fields::draft) fn parse_optional_list(
    value: &str,
    label: &str,
) -> Result<Option<Vec<String>>, String> {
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

pub(in crate::cli::tui::fields::draft) fn optional_string(value: &str) -> Option<String> {
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

pub(in crate::cli::tui::fields::draft) fn parse_optional_number<T>(
    value: &str,
    label: &str,
) -> Result<Option<T>, String>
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

pub(in crate::cli::tui::fields::draft) fn parse_bool(
    value: &str,
    label: &str,
) -> Result<bool, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "on" | "true" | "yes" | "1" => Ok(true),
        "off" | "false" | "no" | "0" => Ok(false),
        _ => Err(format!("{label} must be on or off")),
    }
}

pub(in crate::cli::tui::fields::draft) fn parse_tri_state(
    value: &str,
    label: &str,
) -> Result<Option<bool>, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "" | "auto" | "unset" => Ok(None),
        "on" | "true" | "yes" | "1" => Ok(Some(true)),
        "off" | "false" | "no" | "0" => Ok(Some(false)),
        _ => Err(format!("{label} must be auto, on or off")),
    }
}

pub(in crate::cli::tui::fields::draft) fn parse_string_list(
    value: &str,
    label: &str,
) -> Result<Vec<String>, String> {
    if value.trim().is_empty() {
        return Ok(Vec::new());
    }
    serde_json::from_str::<Vec<String>>(value)
        .map_err(|_| format!("{label} must be a JSON string array"))
}

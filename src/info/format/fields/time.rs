use std::collections::HashMap;

/// Uptime fields derived from the default value (`"26 hours, 3 mins"`):
/// `{days}`, `{hours}` and `{mins}` (days are derived from the hour count).
pub(crate) fn uptime_fields(value: &str) -> HashMap<String, String> {
    let mut fields = HashMap::new();
    let mut hours = None;
    let mut mins = None;
    for part in value.split(", ") {
        let mut tokens = part.split_whitespace();
        let n = tokens.next().and_then(|t| t.parse::<u64>().ok());
        match tokens.next() {
            Some(unit) if unit.starts_with("hour") => hours = n,
            Some(unit) if unit.starts_with("min") => mins = n,
            _ => {}
        }
    }
    if let (Some(h), Some(m)) = (hours, mins) {
        fields.insert("days".to_string(), (h / 24).to_string());
        fields.insert("hours".to_string(), (h % 24).to_string());
        fields.insert("mins".to_string(), m.to_string());
    }
    fields
}

/// Battery fields derived from the default value (`"85% [Charging]"`):
/// `{percent}` (bare number) and `{state}`.
pub(crate) fn battery_fields(value: &str) -> HashMap<String, String> {
    let mut fields = HashMap::new();
    if let Some(open) = value.find('[')
        && let Some(close) = value[open..].find(']')
    {
        let state = value[open + 1..open + close].trim();
        let percent = value[..open].trim().trim_end_matches('%');
        if !state.is_empty() {
            fields.insert("state".to_string(), state.to_string());
        }
        if !percent.is_empty() && percent.chars().all(|c| c.is_ascii_digit()) {
            fields.insert("percent".to_string(), percent.to_string());
        }
    }
    fields
}

/// Datetime fields derived from the default value (`"2026-08-20 12:34:56"`):
/// `{date}` and `{time}`.
pub(crate) fn datetime_fields(value: &str) -> HashMap<String, String> {
    let mut fields = HashMap::new();
    if let Some((date, time)) = value.split_once(' ')
        && date.chars().filter(|c| *c == '-').count() == 2
    {
        fields.insert("date".to_string(), date.to_string());
        fields.insert("time".to_string(), time.to_string());
    }
    fields
}

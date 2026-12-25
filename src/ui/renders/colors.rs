use crate::config::Config;
use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

pub fn get_color_code(key: &str, config: &Config) -> String {
    let value = config
        .colors
        .get(key)
        .map(String::as_str)
        .unwrap_or("White");
    if !is_known_color(value) {
        warn_unknown_color(value);
    }
    color_sgr(value)
}

pub fn color_code_from_name(name: &str) -> &'static str {
    named_color_code(name).unwrap_or("37")
}

/// Named colors shared by the renderers, including the documented dark
/// aliases. Returns `None` for anything that is not a known name.
fn named_color_code(name: &str) -> Option<&'static str> {
    match name.to_lowercase().as_str() {
        "black" | "darkblack" => Some("30"),
        "red" | "darkred" => Some("31"),
        "green" | "darkgreen" => Some("32"),
        "yellow" | "darkyellow" => Some("33"),
        "blue" | "darkblue" => Some("34"),
        "magenta" | "darkmagenta" => Some("35"),
        "cyan" | "darkcyan" => Some("36"),
        "white" => Some("37"),
        "grey" | "gray" | "darkgrey" | "darkgray" => Some("90"),
        _ => None,
    }
}

/// Whether `value` is a color this renderer understands.
pub(super) fn is_known_color(value: &str) -> bool {
    let value = value.trim();
    if let Some(hex) = value.strip_prefix('#') {
        return hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit());
    }
    if !value.is_empty() && value.chars().all(|c| c.is_ascii_digit()) {
        return value.parse::<u8>().is_ok();
    }
    named_color_code(value).is_some()
}

/// Reports an unrecognized color once per value, so typos are visible
/// without spamming one warning per rendered line.
fn warn_unknown_color(value: &str) {
    static WARNED: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    let warned = WARNED.get_or_init(|| Mutex::new(HashSet::new()));
    let Ok(mut warned) = warned.lock() else {
        return;
    };
    if warned.insert(value.to_string()) {
        eprintln!(
            "Warning: unknown color '{}'; using white. Use a name, a 0-255 index or #RRGGBB.",
            value
        );
    }
}

/// Resolves a color value to an SGR parameter string.
/// Supports names (`"Cyan"`), 256-color indexes (`"196"`, `"0"`-`"255"`)
/// and hex RGB (`"#FF0000"`).
pub fn color_sgr(value: &str) -> String {
    let v = value.trim();
    if let Some(hex) = v.strip_prefix('#') {
        let parse = |s: &str| u8::from_str_radix(s, 16).ok();
        if hex.len() == 6
            && let (Some(r), Some(g), Some(b)) =
                (parse(&hex[0..2]), parse(&hex[2..4]), parse(&hex[4..6]))
        {
            return format!("38;2;{};{};{}", r, g, b);
        }
        return "37".to_string();
    }
    if !v.is_empty() && v.chars().all(|c| c.is_ascii_digit()) {
        if let Ok(n) = v.parse::<u8>() {
            return format!("38;5;{}", n);
        }
        return "37".to_string();
    }
    color_code_from_name(v).to_string()
}

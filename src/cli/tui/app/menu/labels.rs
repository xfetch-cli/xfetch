//! Small option label helpers.

pub(in crate::cli::tui::app) fn theme_label(theme: &Option<String>) -> String {
    theme.clone().unwrap_or_else(|| "(none)".to_string())
}

pub(in crate::cli::tui::app) fn on_off(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}

use super::super::util::{join_limited, opt, sanitize};
use sinf::hardware::Display;

pub(crate) fn format(displays: &[Display]) -> String {
    if displays.is_empty() {
        return "N/A".to_string();
    }
    let items: Vec<String> = displays.iter().map(format_display).collect();
    join_limited(items, 4)
}

fn format_display(display: &Display) -> String {
    let mut parts = vec![sanitize(&display.name)];
    if let Some(model) = opt(display.model.as_deref()) {
        parts.push(model);
    }
    if let Some(manufacturer) = opt(display.manufacturer.as_deref()) {
        parts.push(manufacturer);
    }
    if let (Some(width), Some(height)) = (display.width_mm, display.height_mm)
        && width > 0
        && height > 0
    {
        let diagonal_inches = ((width as f64).powi(2) + (height as f64).powi(2)).sqrt() / 25.4;
        parts.push(format!("{diagonal_inches:.1} in"));
    }
    if let (Some(year), Some(week)) = (display.year, display.week) {
        parts.push(format!("{year} W{week:02}"));
    }
    parts.join(" ")
}

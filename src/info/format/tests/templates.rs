use super::super::*;
use std::collections::HashMap;

// Format value default is passthrough.
#[test]
fn test_format_value_default_is_passthrough() {
    let formats = HashMap::new();
    assert_eq!(format_value("os", "Arch Linux", &formats), "Arch Linux");
}

// Format value custom template.
#[test]
fn test_format_value_custom_template() {
    let mut formats = HashMap::new();
    formats.insert("os".to_string(), "OS: {value}".to_string());
    assert_eq!(format_value("os", "Arch Linux", &formats), "OS: Arch Linux");
}

// Format value unknown fields render empty.
#[test]
fn test_format_value_unknown_fields_render_empty() {
    let mut formats = HashMap::new();
    formats.insert("os".to_string(), "[{unknown}] {value}".to_string());
    assert_eq!(format_value("os", "Arch", &formats), "[] Arch");
}

// Format value cpu template.
#[test]
fn test_format_value_cpu_template() {
    let mut formats = HashMap::new();
    formats.insert("cpu".to_string(), "{model} · {cores} núcleos".to_string());
    let v = "Intel(R) Core(TM) i5-7400 CPU @ 3.00GHz (4) @ 3.00 GHz";
    assert_eq!(
        format_value("cpu", v, &formats),
        "Intel Core i5-7400 · 4 núcleos"
    );
}

// Format gpu list default joins with slash.
#[test]
fn test_format_gpu_list_default_joins_with_slash() {
    let formats = HashMap::new();
    let gpus = vec!["A".to_string(), "B".to_string()];
    assert_eq!(format_gpu_list(&gpus, &formats), "A / B");
}

// Format value mem template.
#[test]
fn test_format_value_mem_template() {
    let mut formats = HashMap::new();
    formats.insert(
        "memory".to_string(),
        "{used} / {total} ({percent}%)".to_string(),
    );
    assert_eq!(
        format_value("memory", "2.27 GiB / 7.74 GiB (29%)", &formats),
        "2.27 GiB / 7.74 GiB (29%)"
    );
}

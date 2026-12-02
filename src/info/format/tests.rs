use super::*;
use std::collections::HashMap;

fn fields(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

// Substitute known and unknown fields.
#[test]
fn test_substitute_known_and_unknown_fields() {
    let f = fields(&[("value", "v1"), ("cores", "4")]);
    assert_eq!(substitute("{value}", &f), "v1");
    assert_eq!(substitute("{cores} núcleos", &f), "4 núcleos");
    assert_eq!(substitute("x {nope} y", &f), "x  y");
    assert_eq!(substitute("{cores}{cores}", &f), "44");
}

// Substitute literal braces.
#[test]
fn test_substitute_literal_braces() {
    let f = fields(&[]);
    assert_eq!(substitute("{{value}}", &f), "{value}");
    assert_eq!(substitute("a }} b", &f), "a } b");
    assert_eq!(substitute("{", &f), "{");
    assert_eq!(substitute("}", &f), "}");
    assert_eq!(substitute("unclosed {field", &f), "unclosed {field");
}

// Substitute trims field names.
#[test]
fn test_substitute_trims_field_names() {
    let f = fields(&[("value", "v")]);
    assert_eq!(substitute("{ value }", &f), "v");
}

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

// Cpu fields intel.
#[test]
fn test_cpu_fields_intel() {
    let v = "Intel(R) Core(TM) i5-7400 CPU @ 3.00GHz (4) @ 3.00 GHz";
    let f = cpu_fields(v);
    assert_eq!(f.get("brand").unwrap(), v);
    assert_eq!(f.get("model").unwrap(), "Intel Core i5-7400");
    assert_eq!(f.get("cores").unwrap(), "4");
    assert_eq!(f.get("freq").unwrap(), "3.00 GHz");
}

// Cpu fields amd.
#[test]
fn test_cpu_fields_amd() {
    let v = "AMD Ryzen 7 5800X 8-Core Processor (8) @ 4.70 GHz";
    let f = cpu_fields(v);
    assert_eq!(f.get("model").unwrap(), "AMD Ryzen 7 5800X");
    assert_eq!(f.get("cores").unwrap(), "8");
    assert_eq!(f.get("freq").unwrap(), "4.70 GHz");
}

// Cpu fields apple.
#[test]
fn test_cpu_fields_apple() {
    let v = "Apple M2 Pro (12) @ 2.40 GHz";
    let f = cpu_fields(v);
    assert_eq!(f.get("model").unwrap(), "Apple M2 Pro");
    assert_eq!(f.get("cores").unwrap(), "12");
}

// Cpu fields no suffix.
#[test]
fn test_cpu_fields_no_suffix() {
    let v = "Some Vendor (3) @ 1.00 GHz";
    let f = cpu_fields(v);
    assert_eq!(f.get("model").unwrap(), "Some Vendor");
    assert_eq!(f.get("cores").unwrap(), "3");
}

// Cpu fields unparseable passthrough.
#[test]
fn test_cpu_fields_unparseable_passthrough() {
    let v = "Unknown";
    let f = cpu_fields(v);
    assert_eq!(f.get("brand").unwrap(), "Unknown");
    assert_eq!(f.get("model").unwrap(), "Unknown");
    assert!(!f.contains_key("cores"));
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

// Mem fields.
#[test]
fn test_mem_fields() {
    let f = mem_fields("2.27 GiB / 7.74 GiB (29%)");
    assert_eq!(f.get("used").unwrap(), "2.27 GiB");
    assert_eq!(f.get("total").unwrap(), "7.74 GiB");
    assert_eq!(f.get("percent").unwrap(), "29");
    assert_eq!(mem_fields("0 B / 0 B (0%)").get("percent").unwrap(), "0");
    assert!(mem_fields("Unknown").is_empty());
}

// Disk fields.
#[test]
fn test_disk_fields() {
    let f = disk_fields("0.00 GiB / 3.87 GiB (0%) - overlay");
    assert_eq!(f.get("used").unwrap(), "0.00 GiB");
    assert_eq!(f.get("total").unwrap(), "3.87 GiB");
    assert_eq!(f.get("percent").unwrap(), "0");
    assert_eq!(f.get("fs").unwrap(), "overlay");

    let f = disk_fields("1.00 GiB / 2.00 GiB (50%)");
    assert_eq!(f.get("percent").unwrap(), "50");
    assert!(!f.contains_key("fs"));
}

// Os fields plain.
#[test]
fn test_os_fields_plain() {
    let f = os_fields("Ubuntu 24.04 x86_64");
    assert_eq!(f.get("distro").unwrap(), "Ubuntu");
    assert_eq!(f.get("version").unwrap(), "24.04");
    assert_eq!(f.get("arch").unwrap(), "x86_64");
    assert!(!f.contains_key("wsl"));
}

// Os fields wsl.
#[test]
fn test_os_fields_wsl() {
    let f = os_fields("Ubuntu 24.04 x86_64 (WSL)");
    assert_eq!(f.get("wsl").unwrap(), "WSL");
    let f = os_fields("Ubuntu 24.04 x86_64 (WSL 2, WSLg)");
    assert_eq!(f.get("wsl").unwrap(), "WSL 2, WSLg");
}

// Os fields no version.
#[test]
fn test_os_fields_no_version() {
    let f = os_fields("Arch Linux x86_64");
    assert_eq!(f.get("distro").unwrap(), "Arch Linux");
    assert_eq!(f.get("arch").unwrap(), "x86_64");
    assert!(!f.contains_key("version"));

    let f = os_fields("macOS 15.1 arm64");
    assert_eq!(f.get("distro").unwrap(), "macOS");
    assert_eq!(f.get("version").unwrap(), "15.1");
    assert_eq!(f.get("arch").unwrap(), "arm64");
}

// Uptime fields.
#[test]
fn test_uptime_fields() {
    let f = uptime_fields("3 hours, 12 mins");
    assert_eq!(f.get("days").unwrap(), "0");
    assert_eq!(f.get("hours").unwrap(), "3");
    assert_eq!(f.get("mins").unwrap(), "12");
    let f = uptime_fields("26 hours, 3 mins");
    assert_eq!(f.get("days").unwrap(), "1");
    assert_eq!(f.get("hours").unwrap(), "2");
    let f = uptime_fields("1 hour, 1 min");
    assert_eq!(f.get("hours").unwrap(), "1");
    assert_eq!(f.get("mins").unwrap(), "1");
    assert!(uptime_fields("Unknown").is_empty());
}

// Battery fields.
#[test]
fn test_battery_fields() {
    let f = battery_fields("85% [Charging]");
    assert_eq!(f.get("percent").unwrap(), "85");
    assert_eq!(f.get("state").unwrap(), "Charging");
    let f = battery_fields("40% [Discharging]");
    assert_eq!(f.get("state").unwrap(), "Discharging");
    assert!(battery_fields("N/A").is_empty());
}

// Datetime fields.
#[test]
fn test_datetime_fields() {
    let f = datetime_fields("2026-08-20 12:34:56");
    assert_eq!(f.get("date").unwrap(), "2026-08-20");
    assert_eq!(f.get("time").unwrap(), "12:34:56");
    assert!(datetime_fields("Unknown").is_empty());
}

// Format packages fields.
#[test]
fn test_format_packages_fields() {
    let breakdown = vec![
        ("pacman".to_string(), "1234".to_string()),
        ("aur".to_string(), "25".to_string()),
    ];
    let mut formats = HashMap::new();
    formats.insert(
        "packages".to_string(),
        "pacman: {pacman} · AUR: {aur}".to_string(),
    );
    assert_eq!(
        format_packages("1234 + 25", &breakdown, &formats),
        "pacman: 1234 · AUR: 25"
    );
    let formats = HashMap::new();
    assert_eq!(
        format_packages("1234 + 25", &breakdown, &formats),
        "1234 + 25"
    );
    assert_eq!(
        format_packages("1234 + 25", &breakdown, &formats),
        format_packages("1234 + 25", &breakdown, &formats)
    );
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

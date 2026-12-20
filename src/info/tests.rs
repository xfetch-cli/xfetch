use super::*;

// Get host name.
#[test]
fn test_get_host_name() {
    let host = get_host_name();
    assert!(!host.is_empty(), "host name should not be empty");
}

// Get battery info fallback.
#[test]
fn test_get_battery_info_fallback() {
    let battery = get_battery_info();
    assert!(battery.contains('%') || battery == "N/A");
}

// Get gpu not empty.
#[test]
fn test_get_gpu_not_empty() {
    let gpus = get_gpu_info();
    assert!(!gpus.is_empty(), "GPU list should not be empty");
}

// Get packages not empty.
#[test]
fn test_get_packages_not_empty() {
    let breakdown = get_packages_breakdown();
    let pkgs = packages_info_from_breakdown(&breakdown);
    assert!(!pkgs.is_empty(), "packages should not be empty");
}

// Extended modules produce bounded values and register render nodes.
#[test]
fn extended_modules_probe_and_format() {
    use crate::config::{Config, ModuleConfig};
    use crate::ui::nodes::{get_module_value, prepare_render_tree};

    let keys = [
        "cpu:vendor",
        "cpu:microcode",
        "cpu:topology",
        "cpu:caches",
        "virtualization",
        "cgroup",
        "disk:partitions",
        "interfaces:link",
        "neighbors",
        "firmware",
        "memory:hardware",
        "pci",
        "displays",
        "disk:devices",
        "power_supplies",
        "sensors",
    ];
    let config = Config {
        modules: keys
            .iter()
            .map(|key| ModuleConfig::Simple((*key).to_string()))
            .collect(),
        disable_ip_fetching: Some(true),
        ..Config::default()
    };
    let (info, _) = Info::with_config(&config, false);
    for key in keys {
        let value = get_module_value(&info, key)
            .unwrap_or_else(|| panic!("missing module value for {key}"));
        assert!(!value.is_empty(), "module {key} returned an empty value");
    }
    let nodes = prepare_render_tree(&info, &config.modules, &config);
    assert_eq!(nodes.len(), keys.len());
}

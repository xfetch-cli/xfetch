use super::*;

// Get cpu info is formatted.
#[test]
fn test_get_cpu_info_is_formatted() {
    let cpu = get_cpu_info();
    assert!(cpu.contains("GHz"), "cpu '{}' should show GHz", cpu);
    assert!(
        cpu.contains('('),
        "cpu '{}' should show the core count",
        cpu
    );
}

// Registry brand is available.
#[test]
fn test_registry_brand_is_available() {
    let brand = reg_string(CPU_KEY, BRAND_VALUE);
    assert!(brand.is_some(), "ProcessorNameString should be readable");
}

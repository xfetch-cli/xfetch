use super::*;

// Gpu fields wmic name.
#[test]
fn test_gpu_fields_wmic_name() {
    let f = gpu_fields("NVIDIA GeForce GTX 1060 6GB");
    assert_eq!(f.get("name").unwrap(), "NVIDIA GeForce GTX 1060 6GB");
    assert_eq!(f.get("vendor").unwrap(), "NVIDIA");
    assert_eq!(f.get("model").unwrap(), "GTX 1060");
    assert_eq!(f.get("vram").unwrap(), "6GB");
}

// Gpu fields amd.
#[test]
fn test_gpu_fields_amd() {
    let f = gpu_fields("AMD Radeon RX 6800 16GB");
    assert_eq!(f.get("vendor").unwrap(), "AMD");
    assert_eq!(f.get("model").unwrap(), "RX 6800");
}

// Parse gpu names keeps first and dedupes.
#[test]
fn test_parse_gpu_names_keeps_first_and_dedupes() {
    let out =
        "NVIDIA GeForce RTX 4070\r\nNVIDIA GeForce RTX 4070\r\nIntel UHD Graphics 770\r\n\r\n";
    let gpus = parse_gpu_names(out);
    assert_eq!(
        gpus,
        vec!["NVIDIA GeForce RTX 4070", "Intel UHD Graphics 770"]
    );
}

// Display adapters are deduped.
#[test]
fn test_display_adapters_are_deduped() {
    let gpus = display_adapters();
    let mut unique = gpus.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), gpus.len());
}

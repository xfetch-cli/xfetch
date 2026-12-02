use super::*;

// Bracket content.
#[test]
fn test_bracket_content() {
    assert_eq!(
        bracket_content("GP106 [GeForce GTX 1060 6GB]"),
        Some("GeForce GTX 1060 6GB")
    );
    assert_eq!(bracket_content("No brackets"), None);
}

// Trailing vram.
#[test]
fn test_trailing_vram() {
    assert_eq!(
        trailing_vram("GeForce GTX 1060 6GB"),
        Some("6GB".to_string())
    );
    assert_eq!(
        trailing_vram("Radeon RX 6800 16GB"),
        Some("16GB".to_string())
    );
    assert_eq!(trailing_vram("RTX 4090"), None);
    assert_eq!(trailing_vram("Apple M2 Pro"), None);
}

// Detect vendor.
#[test]
fn test_detect_vendor() {
    assert_eq!(detect_vendor("GeForce GTX 1060 6GB"), Some("NVIDIA"));
    assert_eq!(detect_vendor("NVIDIA GeForce GTX 1060"), Some("NVIDIA"));
    assert_eq!(detect_vendor("Radeon RX 6800"), Some("AMD"));
    assert_eq!(detect_vendor("Intel UHD Graphics 630"), Some("Intel"));
    assert_eq!(detect_vendor("Apple M2 Pro"), Some("Apple"));
    assert_eq!(detect_vendor("Qualcomm Adreno 660"), Some("Qualcomm"));
    assert_eq!(detect_vendor("mystery gpu"), None);
}

// Model from name.
#[test]
fn test_model_from_name() {
    assert_eq!(
        model_from_name("GeForce GTX 1060 6GB", Some("NVIDIA")),
        "GTX 1060"
    );
    assert_eq!(
        model_from_name("NVIDIA GeForce GTX 1060", Some("NVIDIA")),
        "GTX 1060"
    );
    assert_eq!(model_from_name("Apple M2 Pro", Some("Apple")), "M2 Pro");
    assert_eq!(
        model_from_name("Radeon RX 6800 16GB", Some("AMD")),
        "RX 6800"
    );
}

// Fields from name.
#[test]
fn test_fields_from_name() {
    let f = fields_from_name("NVIDIA GeForce GTX 1060 6GB");
    assert_eq!(f.get("name").unwrap(), "NVIDIA GeForce GTX 1060 6GB");
    assert_eq!(f.get("vendor").unwrap(), "NVIDIA");
    assert_eq!(f.get("model").unwrap(), "GTX 1060");
    assert_eq!(f.get("vram").unwrap(), "6GB");

    let f = fields_from_name("GP106 [GeForce GTX 1060 6GB]");
    assert_eq!(f.get("vendor").unwrap(), "NVIDIA");

    let f = fields_from_name("unknown device");
    assert_eq!(f.get("name").unwrap(), "unknown device");
    assert!(!f.contains_key("vendor"));
}

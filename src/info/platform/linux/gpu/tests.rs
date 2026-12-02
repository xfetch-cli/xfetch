use super::*;

// Gpu fields lspci bracket.
#[test]
fn test_gpu_fields_lspci_bracket() {
    let f = gpu_fields("GP106 [GeForce GTX 1060 6GB]");
    assert_eq!(f.get("name").unwrap(), "GeForce GTX 1060 6GB");
    assert_eq!(f.get("vendor").unwrap(), "NVIDIA");
    assert_eq!(f.get("model").unwrap(), "GTX 1060");
    assert_eq!(f.get("vram").unwrap(), "6GB");
}

// Gpu fields plain line.
#[test]
fn test_gpu_fields_plain_line() {
    let f = gpu_fields("NVIDIA GeForce GTX 1060 6GB");
    assert_eq!(f.get("vendor").unwrap(), "NVIDIA");
    assert_eq!(f.get("model").unwrap(), "GTX 1060");
}

// Gpu fields unknown.
#[test]
fn test_gpu_fields_unknown() {
    let f = gpu_fields("mystery hardware");
    assert_eq!(f.get("name").unwrap(), "mystery hardware");
    assert!(!f.contains_key("vendor"));
}

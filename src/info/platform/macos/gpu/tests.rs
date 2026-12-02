use super::*;

// Gpu fields apple silicon.
#[test]
fn test_gpu_fields_apple_silicon() {
    let f = gpu_fields("Apple M2 Pro");
    assert_eq!(f.get("name").unwrap(), "Apple M2 Pro");
    assert_eq!(f.get("vendor").unwrap(), "Apple");
    assert_eq!(f.get("model").unwrap(), "M2 Pro");
}

// Gpu fields metal card.
#[test]
fn test_gpu_fields_metal_card() {
    let f = gpu_fields("NVIDIA GeForce GTX 1060 6GB");
    assert_eq!(f.get("vendor").unwrap(), "NVIDIA");
    assert_eq!(f.get("model").unwrap(), "GTX 1060");
}

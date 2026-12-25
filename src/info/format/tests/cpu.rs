use super::super::*;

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

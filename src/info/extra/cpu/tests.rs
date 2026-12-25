use super::*;
use sinf::system::{CpuCache, CpuCore, CpuSocket, CpuState};

fn sample_details() -> CpuDetails {
    CpuDetails {
        sockets: vec![CpuSocket {
            id: 0,
            cores: vec![CpuCore {
                id: 0,
                cpus: vec![0, 1],
            }],
        }],
        per_cpu: vec![CpuState::default(), CpuState::default()],
        caches: vec![CpuCache {
            level: 1,
            kind: "Data".to_string(),
            size_bytes: 48 * 1024,
            shared_cpus: vec![0],
        }],
        vendor_id: Some("GenuineIntel".to_string()),
        family: Some(6),
        model: Some(158),
        stepping: Some(13),
        microcode: Some("0xf8".to_string()),
        ..CpuDetails::default()
    }
}

#[test]
fn formats_cpu_identity_and_topology() {
    let details = sample_details();
    assert_eq!(
        format_vendor(&details),
        "GenuineIntel (family 6, model 158, stepping 13)"
    );
    assert_eq!(format_microcode(&details), "0xf8");
    assert_eq!(format_topology(&details), "1 sockets, 1 cores, 2 threads");
    assert_eq!(format_caches(&details), "L1 Data 48 KiB");
}

#[test]
fn formats_empty_cpu_details() {
    let empty = CpuDetails::default();
    assert_eq!(format_vendor(&empty), "N/A");
    assert_eq!(format_microcode(&empty), "N/A");
    assert_eq!(format_topology(&empty), "N/A");
    assert_eq!(format_caches(&empty), "N/A");
    assert_eq!(format_temperature(&empty), "N/A");
    assert_eq!(format_power(&empty), "N/A");
}

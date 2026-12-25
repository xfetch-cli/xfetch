use super::*;
use sinf::system::{CGroupCpu, CGroupMemory, CGroupPids};

#[test]
fn formats_cgroup_details() {
    let details = CGroupDetails {
        version: 2,
        path: "/user.slice/demo.scope".to_string(),
        controllers: vec!["cpu".to_string(), "memory".to_string()],
        memory: Some(CGroupMemory {
            limit_bytes: Some(4 * 1024 * 1024 * 1024),
            usage_bytes: Some(1024 * 1024 * 1024),
            ..CGroupMemory::default()
        }),
        cpu: Some(CGroupCpu {
            max_quota_micros: Some(200_000),
            period_micros: Some(100_000),
            ..CGroupCpu::default()
        }),
        pids: Some(CGroupPids {
            current: Some(12),
            max: Some(100),
        }),
        io: None,
        pressure: MemoryPressure::default(),
    };
    assert_eq!(
        format_details(&details),
        "v2 · /user.slice/demo.scope · cpu,memory · memory 1.00 GiB / 4.00 GiB · cpu 2.00 cores · pids 12/max 100"
    );
}

#[test]
fn formats_pressure_values() {
    let pressure = MemoryPressure {
        cpu: Some(Pressure {
            avg10: 1.25,
            avg60: 0.5,
            avg300: 0.1,
            total_micros: 10,
        }),
        memory: None,
        io: None,
    };
    assert_eq!(
        format_pressure(&pressure).as_deref(),
        Some("psi cpu 1.2/0.5/0.1%")
    );
}

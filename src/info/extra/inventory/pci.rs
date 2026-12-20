use super::super::util::{join_limited, opt};
use sinf::hardware::PciDevice;

pub(crate) fn format(devices: &[PciDevice]) -> String {
    if devices.is_empty() {
        return "N/A".to_string();
    }
    let items: Vec<String> = devices.iter().map(format_device).collect();
    join_limited(items, 6)
}

fn format_device(device: &PciDevice) -> String {
    let mut parts = vec![
        format!(
            "{} [{:04x}:{:04x}]",
            device.address, device.vendor_id, device.device_id
        ),
        format!("class 0x{:06x}", device.class),
    ];
    if let Some(driver) = opt(device.driver.as_deref()) {
        parts.push(format!("driver {driver}"));
    }
    if let (Some(speed), Some(width)) = (device.current_link_speed_gtps, device.current_link_width)
        && speed.is_finite()
    {
        parts.push(format!("PCIe {speed:.1} GT/s x{width}"));
    }
    if let Some(node) = device.numa_node {
        parts.push(format!("numa {node}"));
    }
    if let Some(group) = device.iommu_group {
        parts.push(format!("iommu {group}"));
    }
    parts.join(" ")
}

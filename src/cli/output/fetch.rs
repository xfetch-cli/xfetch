use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Serialize)]
pub struct PackageCount {
    pub manager: String,
    pub count: String,
}

#[derive(Debug, Serialize)]
pub struct FetchJson {
    pub schema_version: u32,
    pub name: &'static str,
    pub version: &'static str,
    pub os: String,
    pub kernel: String,
    pub hostname: String,
    pub user: String,
    pub shell: String,
    pub terminal: String,
    pub desktop: String,
    pub cpu: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_temperature: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_power: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_vendor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_microcode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_topology: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_caches: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub virtualization: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cgroup: Option<String>,
    pub gpu: Vec<String>,
    pub memory: String,
    pub swap: String,
    pub disks: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_health: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_io: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_inodes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_partitions: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_devices: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_supplies: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sensors: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub firmware: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_hardware: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pci: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub displays: Option<String>,
    pub battery: String,
    pub uptime: String,
    pub packages: String,
    pub packages_breakdown: Vec<PackageCount>,
    pub datetime: String,
    pub local_ip: String,
    pub local_ip_v6: String,
    pub public_ip: String,
    pub network_interfaces: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interface_links: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub neighbors: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_servers: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wifi: Option<String>,
    pub plugins: BTreeMap<String, Vec<String>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub benchmark: Vec<String>,
}

//! Extended probe formatters built on sinf 0.1.2.

mod cgroup;
mod cpu;
mod disk;
mod inventory;
mod network;
mod power;
mod sensors;
mod util;
mod virtualization;

pub(crate) use cgroup::probe as cgroup_info;
pub(crate) use cpu::{CpuExtras, needed as cpu_needed, probe as cpu_probe};
pub(crate) use disk::probe as disk_partitions;
pub(crate) use inventory::{
    needed as hardware_inventory_needed, probe as hardware_inventory_probe,
};
pub(crate) use network::{links_probe as interface_links, neighbors_probe as neighbors};
pub(crate) use virtualization::probe as virtualization_info;

/// Optional module values backed by the extended probes.
#[derive(Debug, Clone, Default)]
pub struct ExtraInfo {
    pub cpu_vendor: String,
    pub cpu_microcode: String,
    pub cpu_topology: String,
    pub cpu_caches: String,
    pub virtualization: String,
    pub cgroup: String,
    pub disk_partitions: String,
    pub interface_links: String,
    pub neighbors: String,
    pub power_supplies: String,
    pub sensors: String,
    pub firmware: String,
    pub memory_hardware: String,
    pub pci_devices: String,
    pub displays: String,
    pub storage_devices: String,
}

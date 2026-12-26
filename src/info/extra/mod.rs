//! Extended probe formatters built on sinf 0.1.2.

mod cgroup;
mod cpu;
mod disk;
mod inventory;
mod model;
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
    refresh_kind as hardware_refresh_kind,
};
pub use model::ExtraInfo;
pub(crate) use network::{links_probe as interface_links, neighbors_probe as neighbors};
pub(crate) use virtualization::probe as virtualization_info;

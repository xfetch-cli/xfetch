mod cpu;
mod disk;
mod memory;
mod usage;

pub use cpu::get_cpu_info;
pub use disk::{get_disk_health, get_disk_info};
pub use memory::{get_memory_info, get_swap_info};
pub use usage::{get_disk_inodes, get_disk_io};

#[cfg(test)]
use disk::format_disk_health;
#[cfg(test)]
use sinf::disk::{DiskHealth, DiskIo, InodeUsage};
#[cfg(test)]
use sinf::system::System;
#[cfg(test)]
use usage::{format_count, format_disk_io, format_inodes};

#[cfg(test)]
mod tests;

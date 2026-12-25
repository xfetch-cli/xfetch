mod base;
mod cpu;
mod memory;
mod os;
mod time;

pub(crate) use base::{base_fields, module_fields};
pub(crate) use cpu::cpu_fields;
#[allow(unused_imports)]
pub(crate) use memory::{disk_fields, mem_fields, parse_mem_pair};
pub(crate) use os::os_fields;
pub(crate) use time::{battery_fields, datetime_fields, uptime_fields};

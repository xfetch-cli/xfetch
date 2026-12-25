use sinf::system::System;
use std::collections::HashSet;

use super::identity::{format_microcode, format_power, format_temperature, format_vendor};
use super::model::CpuExtras;
use super::topology::{format_caches, format_topology};

pub(crate) fn needed(keys: &HashSet<String>) -> bool {
    [
        "cpu:temp",
        "cpu:power",
        "cpu:vendor",
        "cpu:microcode",
        "cpu:topology",
        "cpu:caches",
    ]
    .iter()
    .any(|key| keys.contains(*key))
}

pub(crate) fn probe(sys: &System, keys: &HashSet<String>) -> CpuExtras {
    let details = sys.cpu_details();
    CpuExtras {
        temperature: if keys.contains("cpu:temp") {
            format_temperature(&details)
        } else {
            String::new()
        },
        power: if keys.contains("cpu:power") {
            format_power(&details)
        } else {
            String::new()
        },
        vendor: if keys.contains("cpu:vendor") {
            format_vendor(&details)
        } else {
            String::new()
        },
        microcode: if keys.contains("cpu:microcode") {
            format_microcode(&details)
        } else {
            String::new()
        },
        topology: if keys.contains("cpu:topology") {
            format_topology(&details)
        } else {
            String::new()
        },
        caches: if keys.contains("cpu:caches") {
            format_caches(&details)
        } else {
            String::new()
        },
    }
}

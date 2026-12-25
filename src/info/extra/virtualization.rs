//! Virtualization and container detection via sinf.

use super::util::{join_limited, opt};
use sinf::system::{System, VirtualizationInfo};

pub(crate) fn probe() -> String {
    format_info(&System::virtualization())
}

fn format_info(info: &VirtualizationInfo) -> String {
    let mut parts = Vec::new();
    if let Some(hypervisor) = opt(info.hypervisor.as_deref()) {
        parts.push(format!("hypervisor: {hypervisor}"));
    }
    if let Some(container) = opt(info.container.as_deref()) {
        parts.push(format!("container: {container}"));
    }
    if parts.is_empty() {
        "none".to_string()
    } else {
        join_limited(parts, 4)
    }
}

#[cfg(test)]
mod tests;

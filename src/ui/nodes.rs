use crate::config::{Config, ModuleConfig};
use crate::info::Info;
use crate::info::format::{format_gpu_list, format_packages, format_value};

const PALETTE_KEY: &str = "palette";
const HEADER_KEY: &str = "header";
const SEP_KEY: &str = "sep";
const DEFAULT_PALETTE_ICON: &str = "";
pub const DEFAULT_MODULE_ICON: &str = "●";
const SEPARATOR: &str = "---";
const UNKNOWN_FALLBACK: &str = "Unknown";
const SQUARES_STYLE: &str = "squares";
const CIRCLES_STYLE: &str = "circles";
const TRIANGLES_STYLE: &str = "triangles";
const LINES_STYLE: &str = "lines";
const ANSI_COLORS: [u8; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

#[derive(Debug)]
pub enum RenderNode {
    Line {
        key: String,
        value: String,
        icon: String,
    },
    Group {
        title: String,
        children: Vec<RenderNode>,
    },
}

fn extract_plugin_icon_and_value(line: &str) -> (String, String) {
    if let Some(first_char) = line.chars().next() {
        let c = first_char as u32;
        let is_private = (0xE000..=0xF8FF).contains(&c)
            || (0xF0000..=0xFFFFD).contains(&c)
            || (0x100000..=0x10FFFD).contains(&c);
        if is_private && line.len() > first_char.len_utf8() {
            let rest = &line[first_char.len_utf8()..];
            if let Some(rest) = rest.strip_prefix(' ') {
                return (first_char.to_string(), rest.to_string());
            }
            return (first_char.to_string(), rest.to_string());
        }
    }
    (String::new(), line.to_string())
}

pub fn prepare_render_tree(
    info: &Info,
    modules: &[ModuleConfig],
    config: &Config,
) -> Vec<RenderNode> {
    let mut nodes = Vec::new();
    for module in modules {
        match module {
            ModuleConfig::Simple(key) => {
                if key == PALETTE_KEY {
                    let val = format_palette(config);
                    let icon = config
                        .icons
                        .get(key)
                        .cloned()
                        .unwrap_or_else(|| DEFAULT_PALETTE_ICON.to_string());
                    nodes.push(RenderNode::Line {
                        key: key.clone(),
                        value: format_value(key, &val, &config.formats),
                        icon,
                    });
                } else if key.starts_with("plugin:") {
                    if let Some(lines) = info.plugin_info.get(key) {
                        for line in lines {
                            let trimmed = line.trim().to_string();
                            let (icon, value) = extract_plugin_icon_and_value(&trimmed);
                            nodes.push(RenderNode::Line {
                                key: key.clone(),
                                value,
                                icon,
                            });
                        }
                    }
                } else {
                    let val = get_module_value(info, key);
                    if let Some(v) = val {
                        let formatted = match key.as_str() {
                            "gpu" if !info.gpu.is_empty() => {
                                format_gpu_list(&info.gpu, &config.formats)
                            }
                            "packages" => {
                                format_packages(&v, &info.packages_breakdown, &config.formats)
                            }
                            _ => format_value(key, &v, &config.formats),
                        };
                        let icon = config
                            .icons
                            .get(key)
                            .cloned()
                            .unwrap_or_else(|| DEFAULT_MODULE_ICON.to_string());
                        nodes.push(RenderNode::Line {
                            key: key.clone(),
                            value: formatted,
                            icon,
                        });
                    }
                }
            }
            ModuleConfig::Group { title, modules } => {
                let children = prepare_render_tree(info, modules, config);
                if !children.is_empty() {
                    nodes.push(RenderNode::Group {
                        title: title.clone(),
                        children,
                    });
                }
            }
        }
    }
    nodes
}

pub(crate) fn get_module_value(info: &Info, key: &str) -> Option<String> {
    match key {
        "os" => Some(info.os.clone()),
        "kernel" => Some(info.kernel.clone()),
        "hostname" | "host" => Some(info.host_name.clone()),
        "wm" => Some(info.desktop.clone()),
        "packages" => Some(info.packages.clone()),
        key if key.starts_with("packages:") => {
            let name = key.strip_prefix("packages:")?;
            info.packages_breakdown
                .iter()
                .find(|(cmd, _)| cmd == name)
                .map(|(_, val)| val.clone())
        }
        "shell" => Some(info.shell.clone()),
        "cpu" => Some(info.cpu.clone()),
        "cpu:temp" => Some(info.cpu_temperature.clone()),
        "cpu:power" => Some(info.cpu_power.clone()),
        "cpu:vendor" => Some(info.extra.cpu_vendor.clone()),
        "cpu:microcode" => Some(info.extra.cpu_microcode.clone()),
        "cpu:topology" => Some(info.extra.cpu_topology.clone()),
        "cpu:caches" => Some(info.extra.cpu_caches.clone()),
        "virtualization" => Some(info.extra.virtualization.clone()),
        "cgroup" => Some(info.extra.cgroup.clone()),
        "gpu" => {
            if info.gpu.is_empty() {
                Some(UNKNOWN_FALLBACK.to_string())
            } else {
                Some(info.gpu.join(" / "))
            }
        }
        "memory" => Some(info.memory.clone()),
        "swap" => Some(info.swap.clone()),
        "disk" => {
            if info.disks.is_empty() {
                Some(UNKNOWN_FALLBACK.to_string())
            } else {
                Some(info.disks[0].clone())
            }
        }
        "disk:health" => Some(info.disk_health.clone()),
        "disk:io" => Some(info.disk_io.clone()),
        "disk:inodes" => Some(info.disk_inodes.clone()),
        "disk:partitions" => Some(info.extra.disk_partitions.clone()),
        "disk:devices" => Some(info.extra.storage_devices.clone()),
        "battery" => Some(info.battery.clone()),
        "power_supplies" => Some(info.extra.power_supplies.clone()),
        "sensors" => Some(info.extra.sensors.clone()),
        "firmware" => Some(info.extra.firmware.clone()),
        "memory:hardware" => Some(info.extra.memory_hardware.clone()),
        "pci" => Some(info.extra.pci_devices.clone()),
        "displays" => Some(info.extra.displays.clone()),
        "uptime" => Some(info.uptime.clone()),
        "terminal" => Some(info.terminal.clone()),
        "user" => Some(info.user.clone()),
        "datetime" => Some(info.datetime.clone()),
        "local_ip" => Some(info.local_ip.clone()),
        "local_ip:v6" => Some(info.local_ip_v6.clone()),
        "public_ip" => Some(info.public_ip.clone()),
        "interfaces" => Some(info.network_interfaces.clone()),
        "interfaces:link" => Some(info.extra.interface_links.clone()),
        "neighbors" => Some(info.extra.neighbors.clone()),
        "dns" => Some(info.dns_servers.clone()),
        "wifi" => Some(info.wifi.clone()),
        PALETTE_KEY => None,
        HEADER_KEY => Some(format!("{}@{}", info.user, info.host_name)),
        SEP_KEY => Some(SEPARATOR.to_string()),
        _ => None,
    }
}

pub(crate) fn format_palette(config: &Config) -> String {
    let style = config.palette_style.as_deref().unwrap_or(SQUARES_STYLE);
    let mut s = String::new();

    match style {
        SQUARES_STYLE => {
            for c in ANSI_COLORS {
                s.push_str(&format!("\x1b[{}m  \x1b[0m ", c + 40));
            }
        }
        CIRCLES_STYLE => {
            for c in ANSI_COLORS {
                s.push_str(&format!("\x1b[{}m●\x1b[0m ", c + 30));
            }
        }
        TRIANGLES_STYLE => {
            for c in ANSI_COLORS {
                s.push_str(&format!("\x1b[{}m▲\x1b[0m ", c + 30));
            }
        }
        LINES_STYLE => {
            for c in ANSI_COLORS {
                s.push_str(&format!("\x1b[{}m███\x1b[0m", c + 30));
            }
        }
        _ => {
            for c in ANSI_COLORS {
                s.push_str(&format!("\x1b[{}m  \x1b[0m ", c + 40));
            }
        }
    }
    s
}

//tests
#[cfg(test)]
mod tests;

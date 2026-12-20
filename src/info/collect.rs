use crate::cache;
use crate::config::{Config, InfoPluginConfig};
use crate::plugins::run_info_plugin;
use sinf::{disk::Disks, hardware::Hardware, network::Networks, system::System};
use std::collections::HashMap;
use std::thread;
use std::time::{Duration, Instant};

use super::extra::{self, CpuExtras, ExtraInfo};
#[cfg(target_os = "linux")]
use super::platform;
use super::types::{
    Info, collect_module_keys, needs_any_packages, needs_disks, needs_network, needs_system,
    system_refresh_kind, unknown,
};
use super::{
    get_battery_info, get_datetime_info, get_gpu_info, get_host_name, get_kernel_info, get_os_info,
    get_packages_breakdown, get_uptime_info, hardware, packages_info_from_breakdown, software,
    system,
};

impl Info {
    pub fn with_config(config: &Config, benchmark: bool) -> (Self, Vec<String>) {
        let _total_start = Instant::now();
        let needed = collect_module_keys(&config.modules);

        // The three sinf containers are independent: initialize them
        // concurrently instead of serially. Only CPU/memory/swap need a
        // `System` instance, and only those resources: `new_all() +
        // refresh_all()` also walks every process, which xfetch never reads
        // (measured ~40x slower on WSL).
        let hardware_needed = extra::hardware_inventory_needed(&needed);
        let (sys, disks, networks, hardware_snapshot) = thread::scope(|s| {
            let sys_h = needs_system(&needed)
                .then(|| s.spawn(|| System::new_with_specifics(system_refresh_kind())));
            let disks_h = needs_disks(&needed).then(|| s.spawn(Disks::new_with_refreshed_list));
            let networks_h =
                needs_network(&needed).then(|| s.spawn(Networks::new_with_refreshed_list));
            let hardware_h = hardware_needed.then(|| s.spawn(Hardware::new));
            (
                sys_h.and_then(|h| h.join().ok()).and_then(|r| r.ok()),
                disks_h.and_then(|h| h.join().ok()).and_then(|r| r.ok()),
                networks_h.and_then(|h| h.join().ok()).and_then(|r| r.ok()),
                hardware_h.and_then(|h| h.join().ok()).and_then(|r| r.ok()),
            )
        });

        let cache_enabled = !config.disable_cache.unwrap_or(false);

        let cached_packages = if cache_enabled {
            cache::get("packages", Duration::from_secs(300))
        } else {
            None
        };

        let ip_enabled =
            needed.contains("public_ip") && !config.disable_ip_fetching.unwrap_or(false);
        let cached_ip = if ip_enabled && cache_enabled {
            cache::get("public_ip", Duration::from_secs(300))
        } else {
            None
        };

        let mut _parallel_elapsed = None;

        let (gpu, battery, datetime, pkg_opt, ip_opt, plugin_info_opt) = thread::scope(|s| {
            let _ps = Instant::now();
            let gpu_h = needed.contains("gpu").then(|| s.spawn(get_gpu_info));
            let battery_h = needed
                .contains("battery")
                .then(|| s.spawn(get_battery_info));
            let datetime_h = needed
                .contains("datetime")
                .then(|| s.spawn(get_datetime_info));
            let pkg_h = (needs_any_packages(&needed) && cached_packages.is_none()).then(|| {
                s.spawn(|| {
                    let breakdown = get_packages_breakdown();
                    let info = packages_info_from_breakdown(&breakdown);
                    (info, breakdown)
                })
            });
            let ip_h = (ip_enabled && cached_ip.is_none())
                .then(|| s.spawn(|| system::get_public_ip_info(true)));
            let plugins_h = (!config.info_plugins.is_empty())
                .then(|| s.spawn(|| load_plugin_info(&config.info_plugins)));

            let gpu = gpu_h.and_then(|h| h.join().ok()).unwrap_or_default();
            let battery = battery_h
                .and_then(|h| h.join().ok())
                .unwrap_or_else(|| "N/A".to_string());
            let datetime = datetime_h.and_then(|h| h.join().ok()).unwrap_or_default();
            let pkg = pkg_h.and_then(|h| h.join().ok());
            let ip = ip_h.and_then(|h| h.join().ok());
            let plugin_info = plugins_h.and_then(|h| h.join().ok()).unwrap_or_default();
            if benchmark {
                _parallel_elapsed = Some(_ps.elapsed());
            }
            (gpu, battery, datetime, pkg, ip, plugin_info)
        });

        let (packages, packages_breakdown) = match cached_packages {
            Some(json) => serde_json::from_str(&json).unwrap_or_else(|_| (unknown(), Vec::new())),
            None => match pkg_opt {
                Some((ref p, ref b)) => {
                    if cache_enabled && let Ok(json) = serde_json::to_string(&(p, b)) {
                        cache::set("packages", &json);
                    }
                    (p.clone(), b.clone())
                }
                None => (unknown(), Vec::new()),
            },
        };

        let public_ip = match cached_ip {
            Some(ip) => ip,
            None => match ip_opt {
                Some(ip) => {
                    if cache_enabled {
                        cache::set("public_ip", &ip);
                    }
                    ip
                }
                None => "N/A".to_string(),
            },
        };

        let plugin_info = plugin_info_opt;

        // Extended probes are opt-in: only run the extra sinf calls when the
        // corresponding module is present in the config.
        let cpu_extras = if extra::cpu_needed(&needed) {
            sys.as_ref()
                .map(|sys| extra::cpu_probe(sys, &needed))
                .unwrap_or_else(|| CpuExtras::unavailable(&needed))
        } else {
            CpuExtras::default()
        };
        let cpu_temperature = cpu_extras.temperature.clone();
        let cpu_power = cpu_extras.power.clone();
        let virtualization = if needed.contains("virtualization") {
            extra::virtualization_info()
        } else {
            String::new()
        };
        let cgroup = if needed.contains("cgroup") {
            extra::cgroup_info(sys.as_ref())
        } else {
            String::new()
        };
        let disk_partitions = if needed.contains("disk:partitions") {
            extra::disk_partitions(disks.as_ref())
        } else {
            String::new()
        };
        let interface_links = if needed.contains("interfaces:link") {
            extra::interface_links(networks.as_ref())
        } else {
            String::new()
        };
        let neighbors = if needed.contains("neighbors") {
            extra::neighbors(networks.as_ref())
        } else {
            String::new()
        };
        let hardware_report = if hardware_needed {
            extra::hardware_inventory_probe(hardware_snapshot.as_ref(), &needed)
        } else {
            Default::default()
        };

        let disk_health = if needed.contains("disk:health") {
            disks
                .as_ref()
                .map(hardware::get_disk_health)
                .unwrap_or_else(|| "N/A".to_string())
        } else {
            String::new()
        };
        let disk_io = if needed.contains("disk:io") {
            disks
                .as_ref()
                .map(hardware::get_disk_io)
                .unwrap_or_else(|| "N/A".to_string())
        } else {
            String::new()
        };
        let disk_inodes = if needed.contains("disk:inodes") {
            disks
                .as_ref()
                .map(hardware::get_disk_inodes)
                .unwrap_or_else(|| "N/A".to_string())
        } else {
            String::new()
        };
        let dns_servers = if needed.contains("dns") {
            networks
                .as_ref()
                .map(system::get_dns_info)
                .unwrap_or_else(|| "N/A".to_string())
        } else {
            String::new()
        };
        let wifi = if needed.contains("wifi") {
            networks
                .as_ref()
                .map(system::get_wifi_info)
                .unwrap_or_else(|| "N/A".to_string())
        } else {
            String::new()
        };

        let bench_lines = if benchmark {
            let total = _total_start.elapsed();
            vec![
                format!(
                    "  Parallel (probes):           {:>6}.{:03}s",
                    _parallel_elapsed.unwrap().as_secs(),
                    _parallel_elapsed.unwrap().subsec_millis()
                ),
                format!(
                    "  Total:                     {:>6}.{:03}s",
                    total.as_secs(),
                    total.subsec_millis()
                ),
            ]
        } else {
            Vec::new()
        };

        (
            Self {
                #[cfg(target_os = "linux")]
                os: platform::wsl::decorate_os(get_os_info(), config.os_wsl_style.as_deref()),
                #[cfg(not(target_os = "linux"))]
                os: get_os_info(),
                kernel: get_kernel_info(),
                host_name: get_host_name(),
                shell: software::get_shell_info(),
                terminal: software::get_terminal_info(),
                cpu: sys.as_ref().map(hardware::get_cpu_info).unwrap_or_default(),
                cpu_temperature,
                cpu_power,
                gpu,
                memory: sys
                    .as_ref()
                    .map(hardware::get_memory_info)
                    .unwrap_or_default(),
                swap: sys
                    .as_ref()
                    .map(hardware::get_swap_info)
                    .unwrap_or_default(),
                disks: disks
                    .as_ref()
                    .map(hardware::get_disk_info)
                    .unwrap_or_default(),
                disk_health,
                disk_io,
                disk_inodes,
                battery,
                uptime: get_uptime_info(),
                packages,
                packages_breakdown,
                desktop: software::get_desktop_info(),
                user: software::get_user_info(),
                datetime,
                local_ip: networks
                    .as_ref()
                    .map(system::get_local_ip_info)
                    .unwrap_or_else(|| "127.0.0.1".to_string()),
                local_ip_v6: networks
                    .as_ref()
                    .map(system::get_ipv6_info)
                    .unwrap_or_else(|| "N/A".to_string()),
                public_ip,
                network_interfaces: networks
                    .as_ref()
                    .map(system::get_network_interfaces_info)
                    .unwrap_or_else(|| "N/A".to_string()),
                dns_servers,
                wifi,
                plugin_info,
                extra: ExtraInfo {
                    cpu_vendor: cpu_extras.vendor,
                    cpu_microcode: cpu_extras.microcode,
                    cpu_topology: cpu_extras.topology,
                    cpu_caches: cpu_extras.caches,
                    virtualization,
                    cgroup,
                    disk_partitions,
                    interface_links,
                    neighbors,
                    power_supplies: hardware_report.power_supplies,
                    sensors: hardware_report.sensors,
                    firmware: hardware_report.firmware,
                    memory_hardware: hardware_report.memory_hardware,
                    pci_devices: hardware_report.pci_devices,
                    displays: hardware_report.displays,
                    storage_devices: hardware_report.storage_devices,
                },
            },
            bench_lines,
        )
    }
}

fn load_plugin_info(plugins: &[InfoPluginConfig]) -> HashMap<String, Vec<String>> {
    // Each plugin is an independent subprocess: run them all at once instead
    // of serially (the plugin API protocol is untouched).
    thread::scope(|s| {
        let handles: Vec<_> = plugins
            .iter()
            .map(|plugin_cfg| {
                s.spawn(move || {
                    let key = format!("plugin:{}", plugin_cfg.plugin);
                    match run_info_plugin(plugin_cfg) {
                        Ok(lines) => Some((key, lines)),
                        Err(err) => {
                            eprintln!("Plugin '{}' error: {}", plugin_cfg.plugin, err);
                            None
                        }
                    }
                })
            })
            .collect();
        handles.into_iter().filter_map(|h| h.join().ok()?).collect()
    })
}

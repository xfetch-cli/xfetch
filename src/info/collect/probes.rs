use crate::config::InfoPluginConfig;
use crate::info::{
    get_battery_info, get_datetime_info, get_gpu_info, get_packages_breakdown,
    packages_info_from_breakdown, system,
};
use std::collections::{HashMap, HashSet};
use std::thread;
use std::time::{Duration, Instant};

use super::plugins::load_plugin_info;

pub(super) struct Input<'a> {
    pub needed: &'a HashSet<String>,
    pub pkg_wanted: bool,
    pub ip_wanted: bool,
    pub plugins: &'a [InfoPluginConfig],
    pub benchmark: bool,
}

pub(super) struct Outputs {
    pub gpu: Vec<String>,
    pub battery: String,
    pub datetime: String,
    pub pkg: Option<(String, Vec<(String, String)>)>,
    pub ip: Option<String>,
    pub plugin_info: HashMap<String, Vec<String>>,
    pub parallel_elapsed: Option<Duration>,
}

impl Outputs {
    /// Fallback used when the probe coordinator thread does not finish.
    pub(super) fn empty() -> Self {
        Self {
            gpu: Vec::new(),
            battery: "N/A".to_string(),
            datetime: String::new(),
            pkg: None,
            ip: None,
            plugin_info: HashMap::new(),
            parallel_elapsed: None,
        }
    }
}

pub(super) fn run(input: Input<'_>) -> Outputs {
    let needed = input.needed;
    let plugins = input.plugins;
    let mut parallel_elapsed = None;
    let (gpu, battery, datetime, pkg, ip, plugin_info) = thread::scope(|s| {
        let ps = Instant::now();
        let gpu_h = needed.contains("gpu").then(|| s.spawn(get_gpu_info));
        let battery_h = needed
            .contains("battery")
            .then(|| s.spawn(get_battery_info));
        let datetime_h = needed
            .contains("datetime")
            .then(|| s.spawn(get_datetime_info));
        let pkg_h = input.pkg_wanted.then(|| {
            s.spawn(|| {
                let breakdown = get_packages_breakdown();
                let info = packages_info_from_breakdown(&breakdown);
                (info, breakdown)
            })
        });
        let ip_h = input
            .ip_wanted
            .then(|| s.spawn(|| system::get_public_ip_info(true)));
        let plugins_h = (!plugins.is_empty()).then(|| s.spawn(|| load_plugin_info(plugins)));

        let gpu = gpu_h.and_then(|h| h.join().ok()).unwrap_or_default();
        let battery = battery_h
            .and_then(|h| h.join().ok())
            .unwrap_or_else(|| "N/A".to_string());
        let datetime = datetime_h.and_then(|h| h.join().ok()).unwrap_or_default();
        let pkg = pkg_h.and_then(|h| h.join().ok());
        let ip = ip_h.and_then(|h| h.join().ok());
        let plugin_info = plugins_h.and_then(|h| h.join().ok()).unwrap_or_default();
        if input.benchmark {
            parallel_elapsed = Some(ps.elapsed());
        }
        (gpu, battery, datetime, pkg, ip, plugin_info)
    });
    Outputs {
        gpu,
        battery,
        datetime,
        pkg,
        ip,
        plugin_info,
        parallel_elapsed,
    }
}

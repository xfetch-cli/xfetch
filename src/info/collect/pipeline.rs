use std::thread;
use std::time::Instant;

use crate::config::Config;
use crate::info::extra;
use crate::info::types::{Info, collect_module_keys, needs_any_packages};

use super::{bench, build, cache, cpu_extras, peripherals, probes, snapshot};

impl Info {
    pub fn with_config(config: &Config, benchmark: bool) -> (Self, Vec<String>) {
        let total_start = Instant::now();
        let needed = collect_module_keys(&config.modules);

        let hardware_needed = extra::hardware_inventory_needed(&needed);

        let cache_enabled = !config.disable_cache.unwrap_or(false);
        let cached_packages = cache::packages(cache_enabled);
        let ip_enabled =
            needed.contains("public_ip") && !config.disable_ip_fetching.unwrap_or(false);
        let cached_ip = if ip_enabled && cache_enabled {
            cache::public_ip(true)
        } else {
            None
        };

        let pkg_wanted = needs_any_packages(&needed) && cached_packages.is_none();
        let ip_wanted = ip_enabled && cached_ip.is_none();
        let input = probes::Input {
            needed: &needed,
            pkg_wanted,
            ip_wanted,
            plugins: &config.info_plugins,
            benchmark,
        };

        // The sinf snapshot and the probe threads are independent: run both
        // groups concurrently so slow probes (winget) start right away and
        // the snapshot never sits on the critical path of short fetches.
        let (snapshot, outputs) = thread::scope(|scope| {
            let probes_h = scope.spawn(move || probes::run(input));
            let snapshot = snapshot::snapshot(&needed, hardware_needed);
            let outputs = probes_h.join().unwrap_or_else(|_| probes::Outputs::empty());
            (snapshot, outputs)
        });
        let probes::Outputs {
            gpu,
            battery,
            datetime,
            pkg,
            ip,
            plugin_info,
            parallel_elapsed,
        } = outputs;

        let (packages, packages_breakdown) =
            cache::resolve_packages(cached_packages, pkg, cache_enabled);
        let public_ip = cache::resolve_public_ip(cached_ip, ip, cache_enabled);

        let cpu = cpu_extras::collect(&needed, snapshot.sys.as_ref());
        let peripherals = peripherals::collect(&needed, &snapshot, hardware_needed);

        let bench_lines = if benchmark {
            bench::lines(total_start.elapsed(), parallel_elapsed)
        } else {
            Vec::new()
        };

        let info = build::info(
            config,
            &snapshot,
            build::Runtime {
                gpu,
                battery,
                datetime,
                packages,
                packages_breakdown,
                public_ip,
                plugin_info,
            },
            cpu,
            peripherals,
        );
        (info, bench_lines)
    }
}

use super::super::model::ModuleInfo;

pub(in crate::cli::modules) const CORE: &[ModuleInfo] = &[
    ModuleInfo {
        key: "os",
        description: "Operating system name and architecture",
        platforms: "all",
    },
    ModuleInfo {
        key: "kernel",
        description: "Kernel version",
        platforms: "all",
    },
    ModuleInfo {
        key: "hostname",
        description: "Machine hostname",
        platforms: "all",
    },
    ModuleInfo {
        key: "host",
        description: "Alias for hostname",
        platforms: "all",
    },
    ModuleInfo {
        key: "user",
        description: "Current user",
        platforms: "all",
    },
    ModuleInfo {
        key: "shell",
        description: "Login shell",
        platforms: "all",
    },
    ModuleInfo {
        key: "terminal",
        description: "Terminal emulator",
        platforms: "all",
    },
    ModuleInfo {
        key: "wm",
        description: "Desktop environment or window manager",
        platforms: "linux,macos,windows",
    },
    ModuleInfo {
        key: "cpu",
        description: "CPU model, cores and frequency",
        platforms: "all",
    },
    ModuleInfo {
        key: "cpu:temp",
        description: "CPU temperature (hwmon/thermal)",
        platforms: "linux",
    },
    ModuleInfo {
        key: "cpu:power",
        description: "CPU package power (RAPL/hwmon)",
        platforms: "linux",
    },
    ModuleInfo {
        key: "cpu:vendor",
        description: "CPU vendor and family/model/stepping",
        platforms: "linux,macos,windows",
    },
    ModuleInfo {
        key: "cpu:microcode",
        description: "CPU microcode revision",
        platforms: "linux,macos,windows",
    },
    ModuleInfo {
        key: "cpu:topology",
        description: "CPU sockets, cores and threads",
        platforms: "linux,windows",
    },
    ModuleInfo {
        key: "cpu:caches",
        description: "CPU cache levels and sizes",
        platforms: "linux,windows",
    },
    ModuleInfo {
        key: "virtualization",
        description: "Hypervisor and container detection",
        platforms: "linux,macos,windows",
    },
    ModuleInfo {
        key: "cgroup",
        description: "Current cgroup limits and usage",
        platforms: "linux",
    },
];

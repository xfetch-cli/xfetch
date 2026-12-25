use super::super::model::ModuleInfo;

pub(in crate::cli::modules) const SYSTEM: &[ModuleInfo] = &[
    ModuleInfo {
        key: "uptime",
        description: "System uptime",
        platforms: "all",
    },
    ModuleInfo {
        key: "packages",
        description: "Installed package count",
        platforms: "all",
    },
    ModuleInfo {
        key: "packages:<manager>",
        description: "Count for one package manager (pacman, dpkg, rpm, apk, nix, brew, flatpak, ...)",
        platforms: "all",
    },
    ModuleInfo {
        key: "datetime",
        description: "Local date and time",
        platforms: "all",
    },
    ModuleInfo {
        key: "local_ip",
        description: "Local IPv4 address",
        platforms: "all",
    },
    ModuleInfo {
        key: "local_ip:v6",
        description: "Local IPv6 address",
        platforms: "all",
    },
    ModuleInfo {
        key: "public_ip",
        description: "Public IP address (network)",
        platforms: "all",
    },
    ModuleInfo {
        key: "interfaces",
        description: "Network interface summary",
        platforms: "all",
    },
    ModuleInfo {
        key: "interfaces:link",
        description: "Network link state, speed, duplex and counters",
        platforms: "linux,macos,windows",
    },
    ModuleInfo {
        key: "neighbors",
        description: "ARP/NDP neighbour table",
        platforms: "linux,macos,windows",
    },
    ModuleInfo {
        key: "dns",
        description: "Configured DNS servers",
        platforms: "linux,windows",
    },
    ModuleInfo {
        key: "wifi",
        description: "Wireless SSID, signal and frequency",
        platforms: "linux,windows",
    },
    ModuleInfo {
        key: "palette",
        description: "Terminal color palette",
        platforms: "all",
    },
    ModuleInfo {
        key: "header",
        description: "user@hostname header",
        platforms: "all",
    },
    ModuleInfo {
        key: "sep",
        description: "Separator line",
        platforms: "all",
    },
    ModuleInfo {
        key: "plugin:<name>",
        description: "Lines returned by an info plugin",
        platforms: "all",
    },
];

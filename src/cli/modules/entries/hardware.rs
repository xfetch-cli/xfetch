use super::super::model::ModuleInfo;

pub(in crate::cli::modules) const HARDWARE: &[ModuleInfo] = &[
    ModuleInfo {
        key: "gpu",
        description: "GPU model and vendor",
        platforms: "all",
    },
    ModuleInfo {
        key: "memory",
        description: "RAM usage",
        platforms: "all",
    },
    ModuleInfo {
        key: "swap",
        description: "Swap usage",
        platforms: "all",
    },
    ModuleInfo {
        key: "disk",
        description: "Disk usage",
        platforms: "all",
    },
    ModuleInfo {
        key: "disk:health",
        description: "SMART health of the first disk",
        platforms: "linux,windows",
    },
    ModuleInfo {
        key: "disk:io",
        description: "I/O counters of the first disk",
        platforms: "linux,windows",
    },
    ModuleInfo {
        key: "disk:inodes",
        description: "Inode usage of the first disk",
        platforms: "linux",
    },
    ModuleInfo {
        key: "disk:partitions",
        description: "Mounted disk partitions and mount options",
        platforms: "linux,windows",
    },
    ModuleInfo {
        key: "disk:devices",
        description: "Physical storage devices",
        platforms: "linux,windows",
    },
    ModuleInfo {
        key: "power_supplies",
        description: "Power supplies: batteries, UPS, mains, USB, wireless",
        platforms: "linux,macos,windows",
    },
    ModuleInfo {
        key: "sensors",
        description: "Hardware sensors: temperature, fan, voltage, power, humidity, energy, PWM",
        platforms: "linux,macos",
    },
    ModuleInfo {
        key: "firmware",
        description: "BIOS, board and chassis inventory",
        platforms: "linux,windows",
    },
    ModuleInfo {
        key: "memory:hardware",
        description: "SMBIOS memory modules and slots",
        platforms: "linux,windows",
    },
    ModuleInfo {
        key: "pci",
        description: "PCI devices with link, NUMA and IOMMU details",
        platforms: "linux,windows",
    },
    ModuleInfo {
        key: "displays",
        description: "Connected display inventory",
        platforms: "linux,windows",
    },
    ModuleInfo {
        key: "battery",
        description: "Battery status",
        platforms: "linux,macos,windows",
    },
];

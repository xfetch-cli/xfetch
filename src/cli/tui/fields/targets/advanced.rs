#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum AdvancedField {
    PaletteStyle,
    KeyWidth,
    FooterText,
    OsWslStyle,
    HeaderIcons,
    Daemon,
    DaemonMinRows,
    DaemonLive,
    DaemonLiveRefresh,
    DaemonLiveModules,
    DaemonLiveReload,
    DisableIpFetching,
    DisableCache,
}

impl AdvancedField {
    pub(crate) const ALL: [Self; 13] = [
        Self::PaletteStyle,
        Self::KeyWidth,
        Self::FooterText,
        Self::OsWslStyle,
        Self::HeaderIcons,
        Self::Daemon,
        Self::DaemonMinRows,
        Self::DaemonLive,
        Self::DaemonLiveRefresh,
        Self::DaemonLiveModules,
        Self::DaemonLiveReload,
        Self::DisableIpFetching,
        Self::DisableCache,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::PaletteStyle => "palette_style",
            Self::KeyWidth => "key_width",
            Self::FooterText => "footer_text",
            Self::OsWslStyle => "os_wsl_style",
            Self::HeaderIcons => "header_icons",
            Self::Daemon => "daemon",
            Self::DaemonMinRows => "daemon_min_rows",
            Self::DaemonLive => "daemon_live",
            Self::DaemonLiveRefresh => "daemon_live_refresh",
            Self::DaemonLiveModules => "daemon_live_modules",
            Self::DaemonLiveReload => "daemon_live_reload",
            Self::DisableIpFetching => "disable_ip_fetching",
            Self::DisableCache => "disable_cache",
        }
    }

    pub(in crate::cli::tui::fields) fn key(self) -> &'static str {
        self.label()
    }
}

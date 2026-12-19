use crate::cli::tui::style::StyleField;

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

    pub(super) fn key(self) -> &'static str {
        self.label()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum LogoField {
    Path,
    Ascii,
    Width,
    Height,
    Gap,
    Padding,
    Type,
    KittyTransfer,
    Kitty,
    Color,
    Colors,
}

impl LogoField {
    pub(crate) const ALL: [Self; 11] = [
        Self::Path,
        Self::Ascii,
        Self::Width,
        Self::Height,
        Self::Gap,
        Self::Padding,
        Self::Type,
        Self::KittyTransfer,
        Self::Kitty,
        Self::Color,
        Self::Colors,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Path => "logo_path",
            Self::Ascii => "ascii",
            Self::Width => "logo_width",
            Self::Height => "logo_height",
            Self::Gap => "logo_gap",
            Self::Padding => "logo_padding",
            Self::Type => "logo_type",
            Self::KittyTransfer => "logo_kitty_transfer",
            Self::Kitty => "logo_kitty",
            Self::Color => "logo_color",
            Self::Colors => "logo_colors",
        }
    }

    pub(super) fn key(self) -> &'static str {
        self.label()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum CustomXField {
    Top,
    Bottom,
    Left,
    Right,
    Fill,
    Padding,
    Width,
    FullMargin,
    GroupTitle,
    Divider,
    DividerBetween,
    ModuleTop,
    ModuleBottom,
    HeaderLines,
    FooterLines,
}

impl CustomXField {
    pub(crate) const ALL: [Self; 15] = [
        Self::Top,
        Self::Bottom,
        Self::Left,
        Self::Right,
        Self::Fill,
        Self::Padding,
        Self::Width,
        Self::FullMargin,
        Self::GroupTitle,
        Self::Divider,
        Self::DividerBetween,
        Self::ModuleTop,
        Self::ModuleBottom,
        Self::HeaderLines,
        Self::FooterLines,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Left => "left",
            Self::Right => "right",
            Self::Fill => "fill",
            Self::Padding => "padding",
            Self::Width => "width",
            Self::FullMargin => "full_margin",
            Self::GroupTitle => "group_title",
            Self::Divider => "divider",
            Self::DividerBetween => "divider_between",
            Self::ModuleTop => "module_top",
            Self::ModuleBottom => "module_bottom",
            Self::HeaderLines => "header_lines",
            Self::FooterLines => "footer_lines",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum AddonField {
    Args,
    TimeoutSecs,
    Style,
    DurationMs,
    Fps,
    Loop,
    FramesPath,
}

impl AddonField {
    pub(crate) const INFO_PLUGIN: [Self; 2] = [Self::Args, Self::TimeoutSecs];
    pub(crate) const LOGO_ANIMATION: [Self; 6] = [
        Self::Style,
        Self::DurationMs,
        Self::Fps,
        Self::Loop,
        Self::TimeoutSecs,
        Self::FramesPath,
    ];
    pub(crate) const EFFECT: [Self; 5] = [
        Self::Args,
        Self::Style,
        Self::DurationMs,
        Self::Fps,
        Self::TimeoutSecs,
    ];
    pub(crate) const EXTENSION: [Self; 2] = [Self::Args, Self::TimeoutSecs];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Args => "args",
            Self::TimeoutSecs => "timeout_secs",
            Self::Style => "style",
            Self::DurationMs => "duration_ms",
            Self::Fps => "fps",
            Self::Loop => "loop",
            Self::FramesPath => "frames_path",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LayerField {
    PreFetch,
    PostRender,
    Args,
    TimeoutSecs,
}

impl LayerField {
    pub(crate) const ALL: [Self; 4] = [
        Self::PreFetch,
        Self::PostRender,
        Self::Args,
        Self::TimeoutSecs,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::PreFetch => "hook pre_fetch",
            Self::PostRender => "hook post_render",
            Self::Args => "args",
            Self::TimeoutSecs => "timeout_secs",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AddonTarget {
    Plugin,
    Effect,
    Extension,
    Layer,
}

#[derive(Debug, Clone)]
pub(crate) enum EditorTarget {
    Style {
        module: String,
        field: StyleField,
    },
    Advanced(AdvancedField),
    Logo(LogoField),
    CustomX(CustomXField),
    Addon {
        target: AddonTarget,
        index: usize,
        field: AddonField,
    },
    Layer {
        index: usize,
        field: LayerField,
    },
    GroupTitle {
        path: Vec<usize>,
        create: bool,
    },
}

impl EditorTarget {
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Self::Style { field, .. } => field.label(),
            Self::Advanced(field) => field.label(),
            Self::Logo(field) => field.label(),
            Self::CustomX(field) => field.label(),
            Self::Addon { field, .. } => field.label(),
            Self::Layer { field, .. } => field.label(),
            Self::GroupTitle { .. } => "group title",
        }
    }
}

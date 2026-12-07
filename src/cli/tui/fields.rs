//! Editable option rows and submenu selection.

use crate::config::Config;
use crate::ui::custom_x::{CustomX, CustomXWidth};
use serde_json::Value;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    Layout,
    Theme,
    ShowKeys,
    ShowColors,
    PreviewAddons,
    Modules,
    Share,
    Plugins,
    Effects,
    Extensions,
    Commands,
    Layers,
    Logo,
    CustomX,
    Advanced,
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Cursor {
    pub selected: usize,
    pub scroll: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Menu {
    Main,
    Modules,
    Share,
    Plugins,
    PluginDetail,
    Effects,
    EffectDetail,
    Extensions,
    ExtensionDetail,
    Commands,
    Layers,
    Resources,
    ModuleDetail,
    Logo,
    CustomX,
    Advanced,
}

impl Menu {
    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Main => "options",
            Self::Modules => {
                "modules (space toggle, enter style, J/K reorder, g group, i in, o out, h share)"
            }
            Self::Share => "share mode (space toggle, esc back)",
            Self::Plugins => "plugins (space toggle, enter options, esc back)",
            Self::PluginDetail => "plugin options (enter edit, space toggle, esc back)",
            Self::Effects => "effects (space toggle, enter options, esc back)",
            Self::EffectDetail => "effect options (enter edit, esc back)",
            Self::Extensions => "extensions (space toggle, enter resources, e options, esc back)",
            Self::ExtensionDetail => "extension options (enter edit, esc back)",
            Self::Commands => "commands (listing; enter/d runs describe, esc back)",
            Self::Layers => "layers (listing; enter/d runs describe, esc back)",
            Self::Resources => "resources (enter edit, esc back)",
            Self::ModuleDetail => "module style",
            Self::Logo => "logo (enter edit, ←/→ cycle, esc back)",
            Self::CustomX => "custom_x (enter edit, esc back)",
            Self::Advanced => "advanced (enter edit/toggle, esc back)",
        }
    }
}

pub(crate) const FIELDS: &[Field] = &[
    Field::Layout,
    Field::Theme,
    Field::ShowKeys,
    Field::ShowColors,
    Field::PreviewAddons,
    Field::Modules,
    Field::Share,
    Field::Plugins,
    Field::Effects,
    Field::Extensions,
    Field::Commands,
    Field::Layers,
    Field::Logo,
    Field::CustomX,
    Field::Advanced,
];

pub(crate) fn label(field: Field) -> &'static str {
    match field {
        Field::Layout => "layout",
        Field::Theme => "theme",
        Field::ShowKeys => "show_keys",
        Field::ShowColors => "show_colors",
        Field::PreviewAddons => "preview_addons",
        Field::Modules => "modules",
        Field::Share => "share",
        Field::Plugins => "plugins",
        Field::Effects => "effects",
        Field::Extensions => "extensions",
        Field::Commands => "commands",
        Field::Layers => "layers",
        Field::Logo => "logo",
        Field::CustomX => "custom_x",
        Field::Advanced => "advanced",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum AdvancedField {
    PaletteStyle,
    KeyWidth,
    FooterText,
    OsWslStyle,
    Daemon,
    DaemonLive,
    DisableIpFetching,
    DisableCache,
}

impl AdvancedField {
    pub(crate) const ALL: [Self; 8] = [
        Self::PaletteStyle,
        Self::KeyWidth,
        Self::FooterText,
        Self::OsWslStyle,
        Self::Daemon,
        Self::DaemonLive,
        Self::DisableIpFetching,
        Self::DisableCache,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::PaletteStyle => "palette_style",
            Self::KeyWidth => "key_width",
            Self::FooterText => "footer_text",
            Self::OsWslStyle => "os_wsl_style",
            Self::Daemon => "daemon",
            Self::DaemonLive => "daemon_live",
            Self::DisableIpFetching => "disable_ip_fetching",
            Self::DisableCache => "disable_cache",
        }
    }

    fn key(self) -> &'static str {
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
}

impl LogoField {
    pub(crate) const ALL: [Self; 8] = [
        Self::Path,
        Self::Ascii,
        Self::Width,
        Self::Height,
        Self::Gap,
        Self::Padding,
        Self::Type,
        Self::KittyTransfer,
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
        }
    }

    fn key(self) -> &'static str {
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
}

impl AddonField {
    pub(crate) const INFO_PLUGIN: [Self; 2] = [Self::Args, Self::TimeoutSecs];
    pub(crate) const LOGO_ANIMATION: [Self; 5] = [
        Self::Style,
        Self::DurationMs,
        Self::Fps,
        Self::Loop,
        Self::TimeoutSecs,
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
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AddonTarget {
    Plugin,
    Effect,
    Extension,
}

#[derive(Debug, Clone)]
pub(crate) enum EditorTarget {
    Style {
        module: String,
        field: super::style::StyleField,
    },
    Advanced(AdvancedField),
    Logo(LogoField),
    CustomX(CustomXField),
    Addon {
        target: AddonTarget,
        index: usize,
        field: AddonField,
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
            Self::GroupTitle { .. } => "group title",
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Editor {
    pub target: EditorTarget,
    pub buffer: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Dirty {
    Advanced(AdvancedField),
    Logo(LogoField),
    CustomX(CustomXField),
}

#[derive(Clone)]
pub(crate) struct ConfigDraft {
    palette_style: Option<String>,
    key_width: Option<usize>,
    footer_text: Option<String>,
    os_wsl_style: Option<String>,
    daemon: bool,
    daemon_live: bool,
    disable_ip_fetching: Option<bool>,
    disable_cache: Option<bool>,
    logo_path: Option<String>,
    ascii: Option<String>,
    logo_width: Option<u32>,
    logo_height: Option<u32>,
    logo_gap: Option<u32>,
    logo_padding: Option<usize>,
    logo_type: Option<String>,
    logo_kitty_transfer: Option<String>,
    custom_x: CustomX,
    dirty: HashSet<Dirty>,
}

impl ConfigDraft {
    pub(crate) fn new(config: &Config) -> Self {
        Self {
            palette_style: config.palette_style.clone(),
            key_width: config.key_width,
            footer_text: config.footer_text.clone(),
            os_wsl_style: config.os_wsl_style.clone(),
            daemon: config.daemon,
            daemon_live: config.daemon_live,
            disable_ip_fetching: config.disable_ip_fetching,
            disable_cache: config.disable_cache,
            logo_path: config.logo_path.clone(),
            ascii: config.ascii.clone(),
            logo_width: config.logo_width,
            logo_height: config.logo_height,
            logo_gap: config.logo_gap,
            logo_padding: config.logo_padding,
            logo_type: config.logo_type.clone(),
            logo_kitty_transfer: config.logo_kitty_transfer.clone(),
            custom_x: config.custom_x.clone().unwrap_or_default(),
            dirty: HashSet::new(),
        }
    }

    pub(crate) fn apply(&self, config: &mut Config) {
        for dirty in &self.dirty {
            match dirty {
                Dirty::Advanced(field) => self.apply_advanced(config, *field),
                Dirty::Logo(field) => self.apply_logo(config, *field),
                Dirty::CustomX(_) => {}
            }
        }
        if self
            .dirty
            .iter()
            .any(|dirty| matches!(dirty, Dirty::CustomX(_)))
        {
            config.custom_x = Some(self.custom_x.clone());
        }
    }

    pub(crate) fn extras(&self, base: &Config) -> Vec<(&'static str, Value)> {
        let mut out = Vec::new();
        for field in AdvancedField::ALL {
            if !self.dirty.contains(&Dirty::Advanced(field)) || !self.advanced_changed(base, field)
            {
                continue;
            }
            out.push((field.key(), self.advanced_value(field)));
        }
        for field in LogoField::ALL {
            if !self.dirty.contains(&Dirty::Logo(field)) || !self.logo_changed(base, field) {
                continue;
            }
            out.push((field.key(), self.logo_value(field)));
        }
        let base_custom = base.custom_x.clone().unwrap_or_default();
        for field in CustomXField::ALL {
            if !self.dirty.contains(&Dirty::CustomX(field))
                || self.custom_x_value(field) == custom_x_field_value(&base_custom, field)
            {
                continue;
            }
            out.push((custom_x_key(field), self.custom_x_value(field)));
        }
        out
    }

    pub(crate) fn advanced_text(&self, field: AdvancedField) -> String {
        match field {
            AdvancedField::PaletteStyle => self.palette_style.clone().unwrap_or_default(),
            AdvancedField::KeyWidth => self.key_width.map(|v| v.to_string()).unwrap_or_default(),
            AdvancedField::FooterText => self.footer_text.clone().unwrap_or_default(),
            AdvancedField::OsWslStyle => self.os_wsl_style.clone().unwrap_or_default(),
            AdvancedField::Daemon => on_off(self.daemon).to_string(),
            AdvancedField::DaemonLive => on_off(self.daemon_live).to_string(),
            AdvancedField::DisableIpFetching => tri_state(self.disable_ip_fetching).to_string(),
            AdvancedField::DisableCache => tri_state(self.disable_cache).to_string(),
        }
    }

    pub(crate) fn logo_text(&self, field: LogoField) -> String {
        match field {
            LogoField::Path => self.logo_path.clone().unwrap_or_default(),
            LogoField::Ascii => self.ascii.clone().unwrap_or_default(),
            LogoField::Width => self.logo_width.map(|v| v.to_string()).unwrap_or_default(),
            LogoField::Height => self.logo_height.map(|v| v.to_string()).unwrap_or_default(),
            LogoField::Gap => self.logo_gap.map(|v| v.to_string()).unwrap_or_default(),
            LogoField::Padding => self.logo_padding.map(|v| v.to_string()).unwrap_or_default(),
            LogoField::Type => self.logo_type.clone().unwrap_or_default(),
            LogoField::KittyTransfer => self.logo_kitty_transfer.clone().unwrap_or_default(),
        }
    }

    pub(crate) fn custom_x_text(&self, field: CustomXField) -> String {
        match field {
            CustomXField::Top => self.custom_x.top.clone().unwrap_or_default(),
            CustomXField::Bottom => self.custom_x.bottom.clone().unwrap_or_default(),
            CustomXField::Left => self.custom_x.left.clone().unwrap_or_default(),
            CustomXField::Right => self.custom_x.right.clone().unwrap_or_default(),
            CustomXField::Fill => self.custom_x.fill.clone().unwrap_or_default(),
            CustomXField::Padding => self
                .custom_x
                .padding
                .map(|v| v.to_string())
                .unwrap_or_default(),
            CustomXField::Width => match &self.custom_x.width {
                Some(CustomXWidth::Fixed(value)) => value.to_string(),
                Some(CustomXWidth::Mode(mode)) => mode.clone(),
                None => String::new(),
            },
            CustomXField::FullMargin => self
                .custom_x
                .full_margin
                .map(|v| v.to_string())
                .unwrap_or_default(),
            CustomXField::GroupTitle => self.custom_x.group_title.clone().unwrap_or_default(),
            CustomXField::Divider => self.custom_x.divider.clone().unwrap_or_default(),
            CustomXField::DividerBetween => {
                self.custom_x.divider_between.clone().unwrap_or_default()
            }
            CustomXField::ModuleTop => self.custom_x.module_top.clone().unwrap_or_default(),
            CustomXField::ModuleBottom => self.custom_x.module_bottom.clone().unwrap_or_default(),
            CustomXField::HeaderLines => {
                serde_json::to_string(&self.custom_x.header_lines).unwrap_or_default()
            }
            CustomXField::FooterLines => {
                serde_json::to_string(&self.custom_x.footer_lines).unwrap_or_default()
            }
        }
    }

    pub(crate) fn set_advanced_text(
        &mut self,
        field: AdvancedField,
        value: &str,
    ) -> Result<(), String> {
        match field {
            AdvancedField::PaletteStyle => self.palette_style = optional_string(value),
            AdvancedField::KeyWidth => self.key_width = parse_optional_number(value, "key_width")?,
            AdvancedField::FooterText => self.footer_text = optional_string(value),
            AdvancedField::OsWslStyle => self.os_wsl_style = optional_string(value),
            AdvancedField::Daemon => self.daemon = parse_bool(value, "daemon")?,
            AdvancedField::DaemonLive => self.daemon_live = parse_bool(value, "daemon_live")?,
            AdvancedField::DisableIpFetching => {
                self.disable_ip_fetching = parse_tri_state(value, "disable_ip_fetching")?
            }
            AdvancedField::DisableCache => {
                self.disable_cache = parse_tri_state(value, "disable_cache")?
            }
        }
        self.dirty.insert(Dirty::Advanced(field));
        Ok(())
    }

    pub(crate) fn set_logo_text(&mut self, field: LogoField, value: &str) -> Result<(), String> {
        match field {
            LogoField::Path => self.logo_path = optional_string(value),
            LogoField::Ascii => self.ascii = optional_string(value),
            LogoField::Width => self.logo_width = parse_optional_number(value, "logo_width")?,
            LogoField::Height => self.logo_height = parse_optional_number(value, "logo_height")?,
            LogoField::Gap => self.logo_gap = parse_optional_number(value, "logo_gap")?,
            LogoField::Padding => self.logo_padding = parse_optional_number(value, "logo_padding")?,
            LogoField::Type => self.logo_type = optional_string(value),
            LogoField::KittyTransfer => self.logo_kitty_transfer = optional_string(value),
        }
        self.dirty.insert(Dirty::Logo(field));
        Ok(())
    }

    pub(crate) fn set_custom_x_text(
        &mut self,
        field: CustomXField,
        value: &str,
    ) -> Result<(), String> {
        match field {
            CustomXField::Top => self.custom_x.top = Some(value.to_string()),
            CustomXField::Bottom => self.custom_x.bottom = Some(value.to_string()),
            CustomXField::Left => self.custom_x.left = Some(value.to_string()),
            CustomXField::Right => self.custom_x.right = Some(value.to_string()),
            CustomXField::Fill => self.custom_x.fill = Some(value.to_string()),
            CustomXField::Padding => {
                self.custom_x.padding = parse_optional_number(value, "custom_x.padding")?
            }
            CustomXField::Width => {
                self.custom_x.width = match value.trim() {
                    "" => None,
                    value => match value.parse::<usize>() {
                        Ok(width) => Some(CustomXWidth::Fixed(width)),
                        Err(_) => Some(CustomXWidth::Mode(value.to_string())),
                    },
                };
            }
            CustomXField::FullMargin => {
                self.custom_x.full_margin = parse_optional_number(value, "custom_x.full_margin")?
            }
            CustomXField::GroupTitle => self.custom_x.group_title = Some(value.to_string()),
            CustomXField::Divider => self.custom_x.divider = Some(value.to_string()),
            CustomXField::DividerBetween => self.custom_x.divider_between = Some(value.to_string()),
            CustomXField::ModuleTop => self.custom_x.module_top = Some(value.to_string()),
            CustomXField::ModuleBottom => self.custom_x.module_bottom = Some(value.to_string()),
            CustomXField::HeaderLines => {
                self.custom_x.header_lines = parse_string_list(value, "custom_x.header_lines")?
            }
            CustomXField::FooterLines => {
                self.custom_x.footer_lines = parse_string_list(value, "custom_x.footer_lines")?
            }
        }
        self.dirty.insert(Dirty::CustomX(field));
        Ok(())
    }

    pub(crate) fn cycle_advanced(&mut self, field: AdvancedField, delta: isize) {
        match field {
            AdvancedField::Daemon => self.daemon = !self.daemon,
            AdvancedField::DaemonLive => self.daemon_live = !self.daemon_live,
            AdvancedField::DisableIpFetching => {
                self.disable_ip_fetching = cycle_tri_state(self.disable_ip_fetching, delta)
            }
            AdvancedField::DisableCache => {
                self.disable_cache = cycle_tri_state(self.disable_cache, delta)
            }
            AdvancedField::PaletteStyle => {
                self.palette_style = cycle_choice(
                    self.palette_style.clone(),
                    &["squares", "circles", "triangles", "lines"],
                    delta,
                )
            }
            AdvancedField::OsWslStyle => {
                self.os_wsl_style = cycle_choice(
                    self.os_wsl_style.clone(),
                    &["off", "minimal", "full"],
                    delta,
                )
            }
            AdvancedField::KeyWidth | AdvancedField::FooterText => return,
        }
        self.dirty.insert(Dirty::Advanced(field));
    }

    pub(crate) fn cycle_logo(&mut self, field: LogoField, delta: isize) {
        match field {
            LogoField::Type => {
                self.logo_type = cycle_choice(self.logo_type.clone(), &["ascii", "image"], delta)
            }
            LogoField::KittyTransfer => {
                self.logo_kitty_transfer =
                    cycle_choice(self.logo_kitty_transfer.clone(), &["inline", "file"], delta)
            }
            _ => return,
        }
        self.dirty.insert(Dirty::Logo(field));
    }

    pub(crate) fn advanced_is_toggle(field: AdvancedField) -> bool {
        matches!(
            field,
            AdvancedField::Daemon
                | AdvancedField::DaemonLive
                | AdvancedField::DisableIpFetching
                | AdvancedField::DisableCache
        )
    }

    fn apply_advanced(&self, config: &mut Config, field: AdvancedField) {
        match field {
            AdvancedField::PaletteStyle => config.palette_style = self.palette_style.clone(),
            AdvancedField::KeyWidth => config.key_width = self.key_width,
            AdvancedField::FooterText => config.footer_text = self.footer_text.clone(),
            AdvancedField::OsWslStyle => config.os_wsl_style = self.os_wsl_style.clone(),
            AdvancedField::Daemon => config.daemon = self.daemon,
            AdvancedField::DaemonLive => config.daemon_live = self.daemon_live,
            AdvancedField::DisableIpFetching => {
                config.disable_ip_fetching = self.disable_ip_fetching
            }
            AdvancedField::DisableCache => config.disable_cache = self.disable_cache,
        }
    }

    fn apply_logo(&self, config: &mut Config, field: LogoField) {
        match field {
            LogoField::Path => config.logo_path = self.logo_path.clone(),
            LogoField::Ascii => config.ascii = self.ascii.clone(),
            LogoField::Width => config.logo_width = self.logo_width,
            LogoField::Height => config.logo_height = self.logo_height,
            LogoField::Gap => config.logo_gap = self.logo_gap,
            LogoField::Padding => config.logo_padding = self.logo_padding,
            LogoField::Type => config.logo_type = self.logo_type.clone(),
            LogoField::KittyTransfer => {
                config.logo_kitty_transfer = self.logo_kitty_transfer.clone()
            }
        }
    }

    fn advanced_changed(&self, base: &Config, field: AdvancedField) -> bool {
        match field {
            AdvancedField::PaletteStyle => self.palette_style != base.palette_style,
            AdvancedField::KeyWidth => self.key_width != base.key_width,
            AdvancedField::FooterText => self.footer_text != base.footer_text,
            AdvancedField::OsWslStyle => self.os_wsl_style != base.os_wsl_style,
            AdvancedField::Daemon => self.daemon != base.daemon,
            AdvancedField::DaemonLive => self.daemon_live != base.daemon_live,
            AdvancedField::DisableIpFetching => {
                self.disable_ip_fetching != base.disable_ip_fetching
            }
            AdvancedField::DisableCache => self.disable_cache != base.disable_cache,
        }
    }

    fn logo_changed(&self, base: &Config, field: LogoField) -> bool {
        match field {
            LogoField::Path => self.logo_path != base.logo_path,
            LogoField::Ascii => self.ascii != base.ascii,
            LogoField::Width => self.logo_width != base.logo_width,
            LogoField::Height => self.logo_height != base.logo_height,
            LogoField::Gap => self.logo_gap != base.logo_gap,
            LogoField::Padding => self.logo_padding != base.logo_padding,
            LogoField::Type => self.logo_type != base.logo_type,
            LogoField::KittyTransfer => self.logo_kitty_transfer != base.logo_kitty_transfer,
        }
    }

    fn advanced_value(&self, field: AdvancedField) -> Value {
        match field {
            AdvancedField::PaletteStyle => string_value(&self.palette_style),
            AdvancedField::KeyWidth => number_value(self.key_width),
            AdvancedField::FooterText => string_value(&self.footer_text),
            AdvancedField::OsWslStyle => string_value(&self.os_wsl_style),
            AdvancedField::Daemon => Value::Bool(self.daemon),
            AdvancedField::DaemonLive => Value::Bool(self.daemon_live),
            AdvancedField::DisableIpFetching => bool_option_value(self.disable_ip_fetching),
            AdvancedField::DisableCache => bool_option_value(self.disable_cache),
        }
    }

    fn logo_value(&self, field: LogoField) -> Value {
        match field {
            LogoField::Path => string_value(&self.logo_path),
            LogoField::Ascii => string_value(&self.ascii),
            LogoField::Width => number_value(self.logo_width),
            LogoField::Height => number_value(self.logo_height),
            LogoField::Gap => number_value(self.logo_gap),
            LogoField::Padding => number_value(self.logo_padding),
            LogoField::Type => string_value(&self.logo_type),
            LogoField::KittyTransfer => string_value(&self.logo_kitty_transfer),
        }
    }

    fn custom_x_value(&self, field: CustomXField) -> Value {
        custom_x_field_value(&self.custom_x, field)
    }
}

fn custom_x_key(field: CustomXField) -> &'static str {
    match field {
        CustomXField::Top => "custom_x.top",
        CustomXField::Bottom => "custom_x.bottom",
        CustomXField::Left => "custom_x.left",
        CustomXField::Right => "custom_x.right",
        CustomXField::Fill => "custom_x.fill",
        CustomXField::Padding => "custom_x.padding",
        CustomXField::Width => "custom_x.width",
        CustomXField::FullMargin => "custom_x.full_margin",
        CustomXField::GroupTitle => "custom_x.group_title",
        CustomXField::Divider => "custom_x.divider",
        CustomXField::DividerBetween => "custom_x.divider_between",
        CustomXField::ModuleTop => "custom_x.module_top",
        CustomXField::ModuleBottom => "custom_x.module_bottom",
        CustomXField::HeaderLines => "custom_x.header_lines",
        CustomXField::FooterLines => "custom_x.footer_lines",
    }
}

fn custom_x_field_value(custom_x: &CustomX, field: CustomXField) -> Value {
    match field {
        CustomXField::Top => string_value(&custom_x.top),
        CustomXField::Bottom => string_value(&custom_x.bottom),
        CustomXField::Left => string_value(&custom_x.left),
        CustomXField::Right => string_value(&custom_x.right),
        CustomXField::Fill => string_value(&custom_x.fill),
        CustomXField::Padding => number_value(custom_x.padding),
        CustomXField::Width => match &custom_x.width {
            Some(width) => serde_json::to_value(width).unwrap_or(Value::Null),
            None => Value::Null,
        },
        CustomXField::FullMargin => number_value(custom_x.full_margin),
        CustomXField::GroupTitle => string_value(&custom_x.group_title),
        CustomXField::Divider => string_value(&custom_x.divider),
        CustomXField::DividerBetween => string_value(&custom_x.divider_between),
        CustomXField::ModuleTop => string_value(&custom_x.module_top),
        CustomXField::ModuleBottom => string_value(&custom_x.module_bottom),
        CustomXField::HeaderLines => {
            serde_json::to_value(&custom_x.header_lines).unwrap_or_default()
        }
        CustomXField::FooterLines => {
            serde_json::to_value(&custom_x.footer_lines).unwrap_or_default()
        }
    }
}

fn string_value(value: &Option<String>) -> Value {
    value
        .as_ref()
        .map(|value| Value::String(value.clone()))
        .unwrap_or(Value::Null)
}

fn number_value<T: serde::Serialize>(value: Option<T>) -> Value {
    value
        .map(|value| serde_json::to_value(value).unwrap_or(Value::Null))
        .unwrap_or(Value::Null)
}

fn bool_option_value(value: Option<bool>) -> Value {
    value.map(Value::Bool).unwrap_or(Value::Null)
}

fn optional_string(value: &str) -> Option<String> {
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

fn parse_optional_number<T>(value: &str, label: &str) -> Result<Option<T>, String>
where
    T: std::str::FromStr,
{
    if value.trim().is_empty() {
        return Ok(None);
    }
    value
        .trim()
        .parse::<T>()
        .map(Some)
        .map_err(|_| format!("{label} must be a number"))
}

fn parse_bool(value: &str, label: &str) -> Result<bool, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "on" | "true" | "yes" | "1" => Ok(true),
        "off" | "false" | "no" | "0" => Ok(false),
        _ => Err(format!("{label} must be on or off")),
    }
}

fn parse_tri_state(value: &str, label: &str) -> Result<Option<bool>, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "" | "auto" | "unset" => Ok(None),
        "on" | "true" | "yes" | "1" => Ok(Some(true)),
        "off" | "false" | "no" | "0" => Ok(Some(false)),
        _ => Err(format!("{label} must be auto, on or off")),
    }
}

fn parse_string_list(value: &str, label: &str) -> Result<Vec<String>, String> {
    if value.trim().is_empty() {
        return Ok(Vec::new());
    }
    serde_json::from_str::<Vec<String>>(value)
        .map_err(|_| format!("{label} must be a JSON string array"))
}

fn cycle_tri_state(value: Option<bool>, delta: isize) -> Option<bool> {
    let mut index = match value {
        None => 0,
        Some(true) => 1,
        Some(false) => 2,
    } as isize;
    index = (index + delta).rem_euclid(3);
    match index {
        0 => None,
        1 => Some(true),
        _ => Some(false),
    }
}

fn cycle_choice(current: Option<String>, choices: &[&str], delta: isize) -> Option<String> {
    let len = choices.len() as isize;
    let index = current
        .as_deref()
        .and_then(|value| choices.iter().position(|choice| *choice == value));
    let next = match index {
        Some(index) => (index as isize + delta).rem_euclid(len) as usize,
        None if delta < 0 => (len - 1) as usize,
        None => 0,
    };
    Some(choices[next].to_string())
}

fn on_off(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}

fn tri_state(value: Option<bool>) -> &'static str {
    match value {
        None => "auto",
        Some(true) => "on",
        Some(false) => "off",
    }
}

#[cfg(test)]
mod tests;

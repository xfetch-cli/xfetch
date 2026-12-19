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
    LayerDetail,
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
            Self::Layers => "layers (space/enter hooks and options; d describe; esc back)",
            Self::LayerDetail => "layer hooks and options (enter edit or toggle, esc back)",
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

#[derive(Debug, Clone)]
pub(crate) struct Editor {
    pub target: EditorTarget,
    pub buffer: String,
    pub cursor: usize,
    undo: Vec<(String, usize)>,
    redo: Vec<(String, usize)>,
}

impl Editor {
    pub(crate) fn new(target: EditorTarget, buffer: String) -> Self {
        let cursor = buffer.chars().count();
        Self {
            target,
            buffer,
            cursor,
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    fn byte_index(&self, char_index: usize) -> usize {
        self.buffer
            .char_indices()
            .nth(char_index)
            .map(|(byte, _)| byte)
            .unwrap_or(self.buffer.len())
    }

    fn remember(&mut self) {
        self.undo.push((self.buffer.clone(), self.cursor));
        if self.undo.len() > 64 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    pub(crate) fn insert_str(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        let normalized: String = text
            .chars()
            .filter_map(|ch| match ch {
                '\n' | '\r' | '\t' => Some(' '),
                other if other.is_control() => None,
                other => Some(other),
            })
            .collect();
        if normalized.is_empty() {
            return;
        }
        self.remember();
        let byte = self.byte_index(self.cursor);
        self.buffer.insert_str(byte, &normalized);
        self.cursor += normalized.chars().count();
    }

    pub(crate) fn insert_char(&mut self, ch: char) {
        if ch.is_control() {
            return;
        }
        self.remember();
        let byte = self.byte_index(self.cursor);
        self.buffer.insert(byte, ch);
        self.cursor += 1;
    }

    pub(crate) fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        self.remember();
        let start = self.byte_index(self.cursor - 1);
        let end = self.byte_index(self.cursor);
        self.buffer.replace_range(start..end, "");
        self.cursor -= 1;
    }

    pub(crate) fn delete(&mut self) {
        if self.cursor >= self.buffer.chars().count() {
            return;
        }
        self.remember();
        let start = self.byte_index(self.cursor);
        let end = self.byte_index(self.cursor + 1);
        self.buffer.replace_range(start..end, "");
    }

    pub(crate) fn delete_word_back(&mut self) {
        if self.cursor == 0 {
            return;
        }
        let chars: Vec<char> = self.buffer.chars().collect();
        let mut start = self.cursor;
        while start > 0 && chars[start - 1].is_whitespace() {
            start -= 1;
        }
        while start > 0 && !chars[start - 1].is_whitespace() {
            start -= 1;
        }
        if start == self.cursor {
            return;
        }
        self.remember();
        let byte_start = self.byte_index(start);
        let byte_end = self.byte_index(self.cursor);
        self.buffer.replace_range(byte_start..byte_end, "");
        self.cursor = start;
    }

    pub(crate) fn kill_to_start(&mut self) {
        if self.cursor == 0 {
            return;
        }
        self.remember();
        let end = self.byte_index(self.cursor);
        self.buffer.replace_range(0..end, "");
        self.cursor = 0;
    }

    pub(crate) fn move_left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub(crate) fn move_right(&mut self) {
        self.cursor = (self.cursor + 1).min(self.buffer.chars().count());
    }

    pub(crate) fn home(&mut self) {
        self.cursor = 0;
    }

    pub(crate) fn end(&mut self) {
        self.cursor = self.buffer.chars().count();
    }

    pub(crate) fn undo(&mut self) {
        if let Some((buffer, cursor)) = self.undo.pop() {
            self.redo
                .push((std::mem::replace(&mut self.buffer, buffer), self.cursor));
            self.cursor = cursor;
        }
    }

    pub(crate) fn redo(&mut self) {
        if let Some((buffer, cursor)) = self.redo.pop() {
            self.undo
                .push((std::mem::replace(&mut self.buffer, buffer), self.cursor));
            self.cursor = cursor;
        }
    }

    pub(crate) fn display(&self, label: &str, width: usize) -> String {
        let prefix = format!("{:<10} ", label);
        let prefix_len = prefix.chars().count();
        let avail = width.saturating_sub(prefix_len + 1).max(8);
        let chars: Vec<char> = self.buffer.chars().collect();
        let mut start = 0usize;
        if self.cursor >= avail {
            start = self.cursor + 1 - avail;
        }
        let mut out = prefix;
        let mut used = 0usize;
        let show_cursor = self.cursor >= start;
        for (index, ch) in chars.iter().enumerate().skip(start) {
            if show_cursor && index == self.cursor {
                out.push('▏');
                used += 1;
                if used >= avail {
                    break;
                }
            }
            if index < self.cursor && !show_cursor {
                continue;
            }
            if used >= avail {
                break;
            }
            out.push(*ch);
            used += 1;
        }
        if show_cursor && self.cursor >= chars.len() && used < avail {
            out.push('▏');
        }
        out
    }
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
    header_icons: Option<Vec<String>>,
    daemon: bool,
    daemon_min_rows: Option<u32>,
    daemon_live: bool,
    daemon_live_refresh: Option<u64>,
    daemon_live_modules: Option<Vec<String>>,
    daemon_live_reload: bool,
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
    logo_kitty: Option<bool>,
    logo_color: Option<String>,
    logo_colors: Option<Vec<String>>,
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
            header_icons: config.header_icons.clone(),
            daemon: config.daemon,
            daemon_min_rows: config.daemon_min_rows,
            daemon_live: config.daemon_live,
            daemon_live_refresh: config.daemon_live_refresh,
            daemon_live_modules: config.daemon_live_modules.clone(),
            daemon_live_reload: config.daemon_live_reload,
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
            logo_kitty: config.logo_kitty,
            logo_color: config.logo_color.clone(),
            logo_colors: config.logo_colors.clone(),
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
            AdvancedField::HeaderIcons => list_text(&self.header_icons),
            AdvancedField::Daemon => on_off(self.daemon).to_string(),
            AdvancedField::DaemonMinRows => number_option(self.daemon_min_rows),
            AdvancedField::DaemonLive => on_off(self.daemon_live).to_string(),
            AdvancedField::DaemonLiveRefresh => number_option(self.daemon_live_refresh),
            AdvancedField::DaemonLiveModules => list_text(&self.daemon_live_modules),
            AdvancedField::DaemonLiveReload => on_off(self.daemon_live_reload).to_string(),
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
            LogoField::Kitty => tri_state(self.logo_kitty).to_string(),
            LogoField::Color => self.logo_color.clone().unwrap_or_default(),
            LogoField::Colors => list_text(&self.logo_colors),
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
            AdvancedField::HeaderIcons => {
                self.header_icons = parse_optional_list(value, "header_icons")?
            }
            AdvancedField::Daemon => self.daemon = parse_bool(value, "daemon")?,
            AdvancedField::DaemonMinRows => {
                self.daemon_min_rows = parse_optional_number(value, "daemon_min_rows")?
            }
            AdvancedField::DaemonLive => self.daemon_live = parse_bool(value, "daemon_live")?,
            AdvancedField::DaemonLiveRefresh => {
                self.daemon_live_refresh = parse_optional_number(value, "daemon_live_refresh")?
            }
            AdvancedField::DaemonLiveModules => {
                self.daemon_live_modules = parse_optional_list(value, "daemon_live_modules")?
            }
            AdvancedField::DaemonLiveReload => {
                self.daemon_live_reload = parse_bool(value, "daemon_live_reload")?
            }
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
            LogoField::Kitty => self.logo_kitty = parse_tri_state(value, "logo_kitty")?,
            LogoField::Color => self.logo_color = optional_string(value),
            LogoField::Colors => self.logo_colors = parse_optional_list(value, "logo_colors")?,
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
            AdvancedField::DaemonLiveReload => self.daemon_live_reload = !self.daemon_live_reload,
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
            AdvancedField::KeyWidth
            | AdvancedField::FooterText
            | AdvancedField::HeaderIcons
            | AdvancedField::DaemonMinRows
            | AdvancedField::DaemonLiveRefresh
            | AdvancedField::DaemonLiveModules => return,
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
            LogoField::Kitty => {
                self.logo_kitty = cycle_tri_state(self.logo_kitty, delta);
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
                | AdvancedField::DaemonLiveReload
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
            AdvancedField::HeaderIcons => config.header_icons = self.header_icons.clone(),
            AdvancedField::Daemon => config.daemon = self.daemon,
            AdvancedField::DaemonMinRows => config.daemon_min_rows = self.daemon_min_rows,
            AdvancedField::DaemonLive => config.daemon_live = self.daemon_live,
            AdvancedField::DaemonLiveRefresh => {
                config.daemon_live_refresh = self.daemon_live_refresh
            }
            AdvancedField::DaemonLiveModules => {
                config.daemon_live_modules = self.daemon_live_modules.clone()
            }
            AdvancedField::DaemonLiveReload => config.daemon_live_reload = self.daemon_live_reload,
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
            LogoField::Kitty => config.logo_kitty = self.logo_kitty,
            LogoField::Color => config.logo_color = self.logo_color.clone(),
            LogoField::Colors => config.logo_colors = self.logo_colors.clone(),
        }
    }

    fn advanced_changed(&self, base: &Config, field: AdvancedField) -> bool {
        match field {
            AdvancedField::PaletteStyle => self.palette_style != base.palette_style,
            AdvancedField::KeyWidth => self.key_width != base.key_width,
            AdvancedField::FooterText => self.footer_text != base.footer_text,
            AdvancedField::OsWslStyle => self.os_wsl_style != base.os_wsl_style,
            AdvancedField::HeaderIcons => self.header_icons != base.header_icons,
            AdvancedField::Daemon => self.daemon != base.daemon,
            AdvancedField::DaemonMinRows => self.daemon_min_rows != base.daemon_min_rows,
            AdvancedField::DaemonLive => self.daemon_live != base.daemon_live,
            AdvancedField::DaemonLiveRefresh => {
                self.daemon_live_refresh != base.daemon_live_refresh
            }
            AdvancedField::DaemonLiveModules => {
                self.daemon_live_modules != base.daemon_live_modules
            }
            AdvancedField::DaemonLiveReload => self.daemon_live_reload != base.daemon_live_reload,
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
            LogoField::Kitty => self.logo_kitty != base.logo_kitty,
            LogoField::Color => self.logo_color != base.logo_color,
            LogoField::Colors => self.logo_colors != base.logo_colors,
        }
    }

    fn advanced_value(&self, field: AdvancedField) -> Value {
        match field {
            AdvancedField::PaletteStyle => string_value(&self.palette_style),
            AdvancedField::KeyWidth => number_value(self.key_width),
            AdvancedField::FooterText => string_value(&self.footer_text),
            AdvancedField::OsWslStyle => string_value(&self.os_wsl_style),
            AdvancedField::HeaderIcons => list_value(&self.header_icons),
            AdvancedField::Daemon => Value::Bool(self.daemon),
            AdvancedField::DaemonMinRows => number_value(self.daemon_min_rows),
            AdvancedField::DaemonLive => Value::Bool(self.daemon_live),
            AdvancedField::DaemonLiveRefresh => number_value(self.daemon_live_refresh),
            AdvancedField::DaemonLiveModules => list_value(&self.daemon_live_modules),
            AdvancedField::DaemonLiveReload => Value::Bool(self.daemon_live_reload),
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
            LogoField::Kitty => bool_option_value(self.logo_kitty),
            LogoField::Color => string_value(&self.logo_color),
            LogoField::Colors => list_value(&self.logo_colors),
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

fn number_option<T: ToString>(value: Option<T>) -> String {
    value.map(|value| value.to_string()).unwrap_or_default()
}

fn list_text(value: &Option<Vec<String>>) -> String {
    value
        .as_ref()
        .map(|items| serde_json::to_string(items).unwrap_or_default())
        .unwrap_or_default()
}

fn list_value(value: &Option<Vec<String>>) -> Value {
    value
        .as_ref()
        .map(|items| serde_json::to_value(items).unwrap_or(Value::Null))
        .unwrap_or(Value::Null)
}

fn parse_optional_list(value: &str, label: &str) -> Result<Option<Vec<String>>, String> {
    if value.trim().is_empty() {
        return Ok(None);
    }
    let items: Vec<String> =
        serde_json::from_str(value).map_err(|_| format!("{label} must be a JSON string array"))?;
    if items.is_empty() {
        Ok(None)
    } else {
        Ok(Some(items))
    }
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

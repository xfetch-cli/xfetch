use crate::ui::custom_x::CustomX;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(untagged)]
pub enum ModuleConfig {
    Simple(String),
    Group {
        title: String,
        modules: Vec<ModuleConfig>,
    },
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Config {
    pub theme: Option<String>,
    pub ascii: Option<String>,
    pub logo_path: Option<String>,
    pub modules: Vec<ModuleConfig>,
    pub show_colors: bool,
    /// Runtime-only color switch used by `--color never`/`--no-color`.
    #[serde(skip)]
    pub no_color: bool,
    pub icons: HashMap<String, String>,
    pub colors: HashMap<String, String>,
    /// Optional per-module display labels for the row key shown in a line.
    /// An entry renames the key; an empty string hides it (icon-only row).
    /// Defaults to the module name when absent.
    pub labels: HashMap<String, String>,
    /// Optional per-module value templates. `{field}` placeholders are
    /// substituted with the module's fields (every module exposes `{value}`
    /// and `{key}`; structured modules add more, e.g. CPU adds `{brand}`,
    /// `{model}`, `{cores}` and `{freq}`). Unknown placeholders render empty;
    /// `{{` and `}}` escape literal braces. An empty map keeps the default
    /// output unchanged.
    pub formats: HashMap<String, String>,
    pub layout: Option<String>,
    pub header_icons: Option<Vec<String>>,
    pub footer_text: Option<String>,
    pub palette_style: Option<String>,
    pub logo_animation: Option<LogoAnimationConfig>,
    /// Intro effects applied to the content lines when the fetch starts
    /// (opt-in: no-op when the effect binary is not installed). Accepts a
    /// single effect or a list — effects play in sequence. Installed as
    /// `xfetch-effect-<plugin>` under the config dir or PATH.
    pub effects: Option<EffectConfigList>,
    pub info_plugins: Vec<InfoPluginConfig>,
    pub config_providers: Vec<ConfigProviderConfig>,
    /// Enabled layers and the fetch hooks they run. Installing a layer makes
    /// its top-level commands available; hooks are opt-in here.
    pub layers: Vec<LayerConfig>,
    pub disable_ip_fetching: Option<bool>,
    pub disable_cache: Option<bool>,
    /// Extra module keys hidden by `xfetch --share`. The default hidden
    /// modules are always hidden; this list adds modules to hide.
    pub share_hide: Vec<String>,
    /// WSL OS presentation: "off" | "minimal" | "full" (Linux only).
    pub os_wsl_style: Option<String>,
    pub logo_width: Option<u32>,
    pub logo_height: Option<u32>,
    pub logo_gap: Option<u32>,
    pub logo_kitty: Option<bool>,
    /// Kitty image transport: `"inline"` (default) sends the pixels inside the
    /// graphics escape; `"file"` writes them to a temporary file that Kitty
    /// reads and deletes. Ignored outside Kitty; failures fall back to inline.
    pub logo_kitty_transfer: Option<String>,
    pub logo_color: Option<String>,
    /// Per-row logo colors: row `i` uses `logo_colors[i % len]`; takes
    /// precedence over `logo_color`.
    pub logo_colors: Option<Vec<String>>,
    pub logo_padding: Option<usize>,
    pub logo_type: Option<String>,
    pub show_keys: bool,
    pub key_width: Option<usize>,
    pub daemon: bool,
    pub daemon_min_rows: Option<u32>,
    /// Live stats daemon: pins the fetch block at the top of the terminal and
    /// re-probes a lightweight module subset every `daemon_live_refresh`
    /// seconds. Sibling of `daemon` (the animated-logo daemon); the existing
    /// daemon is untouched. Disable from the terminal with `--no-daemon-live`,
    /// stop it with `--daemon-live-stop`.
    pub daemon_live: bool,
    /// Seconds between live refreshes (0 disables the interval floor; the
    /// platform policy supplies the default).
    pub daemon_live_refresh: Option<u64>,
    /// Modules shown by the live daemon. Defaults to the platform's live set
    /// (`platform/<os>/live.rs`).
    pub daemon_live_modules: Option<Vec<String>>,
    /// Hot reload for the live daemon: watch the config (and the active theme)
    /// and re-apply changes — modules, colors, layout, logo, refresh cadence —
    /// without restarting. Force-enable from the terminal with
    /// `--daemon-live-reload`.
    pub daemon_live_reload: bool,
    pub custom_x: Option<CustomX>,
}

/// Runtime overrides applied on top of the file, the theme and any config
/// providers. CLI flags always win.
#[derive(Debug, Clone, Default)]
pub struct ConfigOverrides {
    pub theme: Option<String>,
    pub layout: Option<String>,
    pub modules: Option<Vec<ModuleConfig>>,
    pub no_color: bool,
    pub offline: bool,
    pub no_cache: bool,
}

impl ConfigOverrides {
    /// Applies the fields that must be visible before the theme is resolved.
    pub fn apply_before_theme(&self, value: &mut Value) {
        if let Some(theme) = &self.theme
            && let Some(object) = value.as_object_mut()
        {
            object.insert("theme".to_string(), Value::String(theme.clone()));
        }
    }

    /// Applies the remaining fields after the theme and config providers.
    pub fn apply(&self, config: &mut Config) {
        if let Some(layout) = &self.layout {
            config.layout = Some(layout.clone());
        }
        if let Some(modules) = &self.modules {
            config.modules = modules.clone();
        }
        if self.no_color {
            config.no_color = true;
        }
        if self.offline {
            config.disable_ip_fetching = Some(true);
        }
        if self.no_cache {
            config.disable_cache = Some(true);
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(untagged)]
pub enum FramePaths {
    Single(String),
    Multiple(Vec<String>),
}

#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(default)]
pub struct LogoAnimationConfig {
    pub plugin: Option<String>,
    pub fps: Option<u64>,
    pub duration_ms: Option<u64>,
    #[serde(rename = "loop")]
    pub loop_enabled: Option<bool>,
    pub style: Option<String>,
    pub frames_path: Option<FramePaths>,
    /// Safety net in seconds: the core kills the plugin process if it runs
    /// longer. Unset uses `subprocess::DEFAULT_GUEST_TIMEOUT_SECS`; `0`
    /// disables the cap. The plugin's own `with_timeout` budget is the
    /// primary control; this caps even uncooperative plugins.
    pub timeout_secs: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(default)]
pub struct InfoPluginConfig {
    pub plugin: String,
    pub args: Option<Value>,
    /// Safety net in seconds: the core kills the plugin process if it runs
    /// longer. Unset uses `subprocess::DEFAULT_GUEST_TIMEOUT_SECS`; `0`
    /// disables the cap. The plugin's own `with_timeout` budget is the
    /// primary control; this caps even uncooperative plugins.
    pub timeout_secs: Option<u64>,
}

/// Intro effect applied to the content lines (`"effects"` in config). The
/// effect plugin receives the rendered lines and returns per-frame variants
/// (`xfetch-effect-api`); opt-in — nothing happens when the binary is missing.
#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(default)]
pub struct EffectConfig {
    pub plugin: Option<String>,
    pub style: Option<String>,
    pub duration_ms: Option<u64>,
    pub fps: Option<u64>,
    pub args: Option<Value>,
    /// Safety net in seconds: the core kills the effect process if it runs
    /// longer. Unset uses `subprocess::DEFAULT_GUEST_TIMEOUT_SECS`; `0`
    /// disables the cap. The effect's own `with_timeout` budget is the
    /// primary control.
    pub timeout_secs: Option<u64>,
}

/// The `"effects"` config value: a single effect or a list of effects played
/// in sequence. Kept untagged so existing single-object configs keep working.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(untagged)]
pub enum EffectConfigList {
    Single(EffectConfig),
    Multiple(Vec<EffectConfig>),
}

impl Config {
    /// The configured effects in play order (empty when none configured).
    pub fn effects_list(&self) -> Vec<&EffectConfig> {
        match &self.effects {
            None => Vec::new(),
            Some(EffectConfigList::Single(cfg)) => vec![cfg],
            Some(EffectConfigList::Multiple(list)) => list.iter().collect(),
        }
    }
}

/// One enabled layer and the fetch hooks it may run.
#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(default)]
pub struct LayerConfig {
    pub layer: String,
    pub hooks: Vec<LayerHook>,
    pub args: Option<Value>,
    /// Safety net in seconds for native layers. Unset uses the core default;
    /// `0` disables the cap. Wasm layers keep their manifest limit.
    pub timeout_secs: Option<u64>,
}

/// Fetch-pipeline hook stages a layer can opt into.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LayerHook {
    /// Transform the resolved config before probes and rendering.
    PreFetch,
    /// Transform the rendered content lines before effects and printing.
    PostRender,
}

impl LayerConfig {
    pub fn has_hook(&self, hook: LayerHook) -> bool {
        self.hooks.contains(&hook)
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
#[serde(default)]
pub struct ConfigProviderConfig {
    pub extension: String,
    pub args: Option<Value>,
    /// Safety net in seconds: the core kills the extension process if it
    /// runs longer. Unset uses `subprocess::DEFAULT_GUEST_TIMEOUT_SECS`; `0`
    /// disables the cap. The extension's own `with_timeout` budget is the
    /// primary control; this caps even uncooperative extensions.
    pub timeout_secs: Option<u64>,
}

impl Default for Config {
    fn default() -> Self {
        let mut icons = HashMap::new();
        icons.insert("os".to_string(), "\u{f17c}".to_string());
        icons.insert("kernel".to_string(), "\u{f17c}".to_string());
        icons.insert("hostname".to_string(), "\u{f109}".to_string());
        icons.insert("wm".to_string(), "\u{f08e}".to_string());
        icons.insert("packages".to_string(), "\u{f187}".to_string());
        icons.insert("shell".to_string(), "\u{f0e7}".to_string());
        icons.insert("cpu".to_string(), "\u{f2db}".to_string());
        icons.insert("gpu".to_string(), "\u{f0b9}".to_string());
        icons.insert("memory".to_string(), "\u{e266}".to_string());
        icons.insert("disk".to_string(), "\u{f0a0}".to_string());
        icons.insert("battery".to_string(), "\u{f240}".to_string());
        icons.insert("uptime".to_string(), "\u{f253}".to_string());
        icons.insert("terminal".to_string(), "\u{f0e7}".to_string());
        icons.insert("palette".to_string(), "\u{f0eb}".to_string());

        let mut colors = HashMap::new();
        colors.insert("os".to_string(), "Cyan".to_string());
        colors.insert("kernel".to_string(), "White".to_string());
        colors.insert("wm".to_string(), "Blue".to_string());

        Self {
            theme: None,
            ascii: None,
            logo_path: None,
            modules: vec![
                ModuleConfig::Simple("os".to_string()),
                ModuleConfig::Simple("kernel".to_string()),
                ModuleConfig::Simple("uptime".to_string()),
                ModuleConfig::Simple("packages".to_string()),
                ModuleConfig::Simple("wm".to_string()),
                ModuleConfig::Simple("shell".to_string()),
                ModuleConfig::Simple("disk".to_string()),
                ModuleConfig::Simple("cpu".to_string()),
                ModuleConfig::Simple("gpu".to_string()),
                ModuleConfig::Simple("memory".to_string()),
                ModuleConfig::Simple("battery".to_string()),
            ],
            show_colors: true,
            no_color: false,
            icons,
            colors,
            labels: HashMap::new(),
            formats: HashMap::new(),
            layout: None,
            header_icons: None,
            footer_text: None,
            palette_style: None,
            logo_animation: None,
            effects: None,
            info_plugins: Vec::new(),
            config_providers: Vec::new(),
            layers: Vec::new(),
            disable_ip_fetching: None,
            disable_cache: None,
            share_hide: Vec::new(),
            os_wsl_style: None,
            logo_width: None,
            logo_height: None,
            logo_gap: None,
            logo_kitty: None,
            logo_kitty_transfer: None,
            logo_color: None,
            logo_colors: None,
            logo_padding: None,
            logo_type: None,
            show_keys: false,
            key_width: None,
            daemon: false,
            daemon_min_rows: None,
            daemon_live: false,
            daemon_live_refresh: None,
            daemon_live_modules: None,
            daemon_live_reload: false,
            custom_x: None,
        }
    }
}

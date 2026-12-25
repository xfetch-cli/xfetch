use crate::ui::custom_x::CustomX;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::animation::LogoAnimationConfig;
use super::effects::EffectConfigList;
use super::layers::LayerConfig;
use super::module::ModuleConfig;
use super::plugins::InfoPluginConfig;
use super::providers::ConfigProviderConfig;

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

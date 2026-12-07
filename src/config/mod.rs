mod generate;
mod load;
mod model;

pub use generate::{generate_config, write_default_config};
pub use load::{
    apply_theme_to_config, config_dir, config_search_dirs, default_config_path, default_themes_dir,
    load_config, load_config_file, load_config_raw, load_config_with_overrides,
    parse_jsonc_file_strict, parse_jsonc_str_strict, resolve_theme_path,
};
pub use model::{
    Config, ConfigOverrides, ConfigProviderConfig, EffectConfig, EffectConfigList, FramePaths,
    InfoPluginConfig, LayerHook, LogoAnimationConfig, ModuleConfig,
};

#[allow(unused_imports)]
pub use model::LayerConfig;

#[cfg(test)]
pub(crate) use generate::GEN_CONFIG_TEMPLATE;
#[cfg(test)]
pub(crate) use json_comments::StripComments;
#[cfg(test)]
pub(crate) use serde_json::Value;
#[cfg(test)]
pub(crate) use std::io::Read;

#[cfg(test)]
mod tests;

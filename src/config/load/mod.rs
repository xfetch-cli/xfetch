mod inner;
mod merge;
mod modes;
mod parse;
mod paths;
mod theme;

pub use modes::{load_config, load_config_file, load_config_raw, load_config_with_overrides};
pub use parse::{parse_jsonc_file_strict, parse_jsonc_str_strict};
pub use paths::{
    config_dir, config_search_dirs, default_config_path, default_themes_dir, resolve_theme_path,
};
pub use theme::apply_theme_to_config;

use crate::config::ConfigOverrides;

use super::file::check_config_file;
use super::values::check_config_values;

pub(crate) fn check_configuration(
    checks: &mut Vec<crate::cli::doctor::Check>,
    fixes: &mut Vec<crate::cli::doctor::Fix>,
    fix: bool,
    config_path: Option<String>,
    overrides: &ConfigOverrides,
) -> crate::config::Config {
    let path = config_path
        .as_ref()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(crate::config::default_config_path);

    check_config_file(checks, fixes, fix, &path);

    let config = crate::config::load_config_with_overrides(config_path, overrides);
    check_config_values(checks, &config);

    config
}

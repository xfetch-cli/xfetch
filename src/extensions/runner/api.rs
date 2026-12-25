use super::run_config_provider_with_operation;
use crate::config::ConfigProviderConfig;
use crate::extensions::types::{ProviderOperation, ProviderResource};

pub fn run_config_provider(
    config: &ConfigProviderConfig,
    current_config: &serde_json::Value,
) -> Result<serde_json::Value, String> {
    Ok(
        run_config_provider_with_operation(config, current_config, ProviderOperation::Apply, None)?
            .config,
    )
}

/// Describes the editable resources of one extension.
pub fn describe_config_provider(
    config: &ConfigProviderConfig,
    current_config: &serde_json::Value,
) -> Result<Vec<ProviderResource>, String> {
    Ok(run_config_provider_with_operation(
        config,
        current_config,
        ProviderOperation::Describe,
        None,
    )?
    .resources)
}

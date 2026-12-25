use crate::extensions::types::ProviderResource;

pub(crate) struct ProviderOutput {
    pub config: serde_json::Value,
    pub resources: Vec<ProviderResource>,
}

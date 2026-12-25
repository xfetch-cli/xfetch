use std::collections::HashSet;

#[derive(Debug, Default)]
pub(crate) struct CpuExtras {
    pub temperature: String,
    pub power: String,
    pub vendor: String,
    pub microcode: String,
    pub topology: String,
    pub caches: String,
}

impl CpuExtras {
    pub(crate) fn unavailable(keys: &HashSet<String>) -> Self {
        let field = |key: &str| {
            if keys.contains(key) {
                "N/A".to_string()
            } else {
                String::new()
            }
        };
        Self {
            temperature: field("cpu:temp"),
            power: field("cpu:power"),
            vendor: field("cpu:vendor"),
            microcode: field("cpu:microcode"),
            topology: field("cpu:topology"),
            caches: field("cpu:caches"),
        }
    }
}

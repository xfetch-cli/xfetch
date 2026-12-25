use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
pub struct ModuleInfo {
    pub key: &'static str,
    pub description: &'static str,
    pub platforms: &'static str,
}

/// Plain-text output returned by a command addon.
#[derive(Debug, Clone)]
pub struct CommandOutput {
    pub lines: Vec<String>,
    pub raw: String,
}

impl CommandOutput {
    pub(super) fn from_bytes(bytes: &[u8]) -> Self {
        let raw = String::from_utf8_lossy(bytes).to_string();
        let lines = raw.lines().map(str::to_string).collect();
        Self { lines, raw }
    }
}

/// Description returned by the command addon `describe` operation.
#[derive(Debug, Clone, Default)]
pub struct CommandDescription {
    pub name: String,
    pub version: String,
    pub description: String,
    pub usage: String,
}

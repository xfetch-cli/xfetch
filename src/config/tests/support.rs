use crate::config::{Read, StripComments, Value};

pub(super) fn parse_jsonc_str(content: &str) -> Option<Value> {
    let content = content.strip_prefix('\u{feff}').unwrap_or(content);
    let mut stripped = StripComments::new(content.as_bytes());
    let mut clean = String::new();
    stripped.read_to_string(&mut clean).ok()?;
    serde_json::from_str(&clean).ok()
}

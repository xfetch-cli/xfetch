use json_comments::StripComments;
use serde_json::Value;
use std::fs;
use std::io::Read;
use std::path::Path;

pub(super) fn parse_jsonc_file(path: &Path) -> Option<Value> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) => {
            if path.exists() {
                crate::runtime::warn(format!(
                    "Could not read config '{}': {}; using defaults.",
                    path.display(),
                    err
                ));
            }
            return None;
        }
    };
    match parse_jsonc_str_strict(&content) {
        Ok(value) => Some(value),
        Err(err) => {
            crate::runtime::warn(format!(
                "Config '{}' is invalid ({}); using defaults. Run 'xfetch config validate'.",
                path.display(),
                err
            ));
            None
        }
    }
}

/// Strict JSONC parsing used by `xfetch config validate`.
pub fn parse_jsonc_file_strict(path: &Path) -> Result<Value, String> {
    let content = fs::read_to_string(path)
        .map_err(|err| format!("cannot read {}: {}", path.display(), err))?;
    parse_jsonc_str_strict(&content)
}

pub fn parse_jsonc_str_strict(content: &str) -> Result<Value, String> {
    let content = content.strip_prefix('\u{feff}').unwrap_or(content);
    let mut stripped = StripComments::new(content.as_bytes());
    let mut clean = String::new();
    stripped
        .read_to_string(&mut clean)
        .map_err(|err| format!("failed to strip comments: {}", err))?;
    serde_json::from_str(&clean).map_err(|err| {
        format!(
            "invalid JSON at line {}, column {}: {}",
            err.line(),
            err.column(),
            err
        )
    })
}

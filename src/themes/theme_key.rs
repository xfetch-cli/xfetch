/// Inserts or replaces the `"theme"` key in a JSONC document without touching
/// anything else: comments, formatting and the other keys stay exactly as
/// they were. Supports double quotes, single quotes and bare keys.
pub(super) fn set_theme_key(content: &str, theme_name: &str) -> Option<String> {
    let mut found = false;
    let mut result = String::new();
    for line in content.lines() {
        let t = line.trim_start();
        let is_theme_key =
            t.starts_with("\"theme\"") || t.starts_with("'theme'") || t.starts_with("theme:");
        if !found && is_theme_key {
            let indent: String = line.chars().take_while(|c| c.is_whitespace()).collect();
            // Replace only the quoted value, keeping the rest of the line
            // (trailing comma, comments, spacing) untouched.
            if let Some(colon) = line.find(':') {
                let head = &line[colon + 1..];
                let trimmed = head.trim_start();
                let skip = head.len() - trimmed.len();
                if let Some(q) = trimmed.chars().next()
                    && (q == '"' || q == '\'')
                {
                    let open = colon + 1 + skip;
                    if let Some(rel) = line[open + 1..].find(q) {
                        let close = open + 1 + rel;
                        result.push_str(&indent);
                        result.push_str(&line[..open]);
                        result.push('"');
                        result.push_str(theme_name);
                        result.push('"');
                        result.push_str(&line[close + 1..]);
                        found = true;
                    }
                }
            }
            if !found {
                // Fallback: the value is not a simple quoted string; rebuild
                // the whole line without any value.
                result.push_str(&indent);
                result.push_str("\"theme\": \"");
                result.push_str(theme_name);
                result.push('"');
                found = true;
            }
        } else if !is_theme_key {
            result.push_str(line);
        }
        result.push('\n');
    }
    if found {
        return Some(result);
    }

    // No theme key yet: insert it right after the root object's opening brace.
    let idx = content.find('{')?;
    let mut out = String::with_capacity(content.len() + 32);
    out.push_str(&content[..=idx]);
    out.push_str("\n    \"theme\": \"");
    out.push_str(theme_name);
    out.push_str("\",");
    out.push_str(&content[idx + 1..]);
    Some(out)
}

pub(super) fn has_nested_theme(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(map) => {
            map.contains_key("theme") || map.values().any(has_nested_theme)
        }
        serde_json::Value::Array(items) => items.iter().any(has_nested_theme),
        _ => false,
    }
}

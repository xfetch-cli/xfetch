use serde_json::Value;

pub(crate) fn lookup<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    let mut current = value;
    for part in key.split('.') {
        current = match current {
            Value::Object(map) => map.get(part)?,
            Value::Array(items) => items.get(part.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(current)
}

pub(crate) fn remove_top_level_key(content: &str, key: &str) -> Option<String> {
    let double = format!("\"{}\"", key);
    let single = format!("'{}'", key);
    let bare = format!("{}:", key);
    let mut changed = false;
    let mut output = String::new();
    for line in content.lines() {
        let trimmed = line.trim_start();
        let is_key = trimmed.starts_with(&double)
            || trimmed.starts_with(&single)
            || trimmed.starts_with(&bare);
        if !changed && is_key {
            changed = true;
            continue;
        }
        output.push_str(line);
        output.push('\n');
    }
    changed.then_some(output)
}

/// Replaces a top-level quoted string without touching comments or the rest of
/// the document. Returns `None` when the key cannot be edited in place.
pub(crate) fn set_top_level_string(content: &str, key: &str, value: &str) -> Option<String> {
    let mut found = false;
    let mut result = String::new();
    let double = format!("\"{}\"", key);
    let single = format!("'{}'", key);
    let bare = format!("{}:", key);

    for line in content.lines() {
        let trimmed = line.trim_start();
        let is_key = trimmed.starts_with(&double)
            || trimmed.starts_with(&single)
            || trimmed.starts_with(&bare);
        if !found && is_key {
            if let Some(colon) = line.find(':') {
                let head = &line[colon + 1..];
                let trimmed_head = head.trim_start();
                let skip = head.len() - trimmed_head.len();
                if let Some(quote) = trimmed_head.chars().next()
                    && (quote == '"' || quote == '\'')
                {
                    let open = colon + 1 + skip;
                    if let Some(relative) = line[open + 1..].find(quote) {
                        let close = open + 1 + relative;
                        result.push_str(&line[..open]);
                        result.push('"');
                        result.push_str(value);
                        result.push('"');
                        result.push_str(&line[close + 1..]);
                        found = true;
                        result.push('\n');
                        continue;
                    }
                }
            }
            if !found {
                let indent: String = line.chars().take_while(|c| c.is_whitespace()).collect();
                result.push_str(&indent);
                result.push('"');
                result.push_str(key);
                result.push_str("\": \"");
                result.push_str(value);
                result.push('"');
                found = true;
                result.push('\n');
                continue;
            }
        }
        result.push_str(line);
        result.push('\n');
    }

    if found {
        return Some(result);
    }

    let index = content.find('{')?;
    let rest = &content[index + 1..];
    let rest_trimmed = rest.trim_start();
    let needs_comma = !(rest_trimmed.is_empty() || rest_trimmed.starts_with('}'));
    let mut output = String::with_capacity(content.len() + key.len() + value.len() + 8);
    output.push_str(&content[..=index]);
    output.push_str("\n    \"");
    output.push_str(key);
    output.push_str("\": \"");
    output.push_str(value);
    output.push('"');
    if needs_comma {
        output.push(',');
    }
    output.push_str(rest);
    Some(output)
}

use super::fields::{base_fields, module_fields};
use std::collections::HashMap;

/// Substitutes `{field}` placeholders in a template with the given fields.
/// Unknown fields render empty; `{{` and `}}` escape literal braces.
pub fn substitute(template: &str, fields: &HashMap<String, String>) -> String {
    let mut out = String::with_capacity(template.len());
    let mut chars = template.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' => match chars.peek() {
                Some('{') => {
                    chars.next();
                    out.push('{');
                }
                Some(_) => {
                    let mut name = String::new();
                    for ch in chars.by_ref() {
                        if ch == '}' {
                            if let Some(v) = fields.get(name.trim()) {
                                out.push_str(v);
                            }
                            name.clear();
                            break;
                        }
                        if ch == '{' {
                            out.push('{');
                            out.push_str(&name);
                            name.clear();
                            break;
                        }
                        name.push(ch);
                    }
                    if !name.is_empty() {
                        out.push('{');
                        out.push_str(&name);
                    }
                }
                None => out.push('{'),
            },
            '}' => {
                if chars.peek() == Some(&'}') {
                    chars.next();
                    out.push('}');
                } else {
                    out.push('}');
                }
            }
            other => out.push(other),
        }
    }
    out
}

/// Formats a module value with the configured template (`formats` in
/// config). Without a template the value passes through unchanged.
pub fn format_value(key: &str, value: &str, formats: &HashMap<String, String>) -> String {
    let template = formats.get(key).map(String::as_str).unwrap_or("{value}");
    let mut fields = base_fields(key, value);
    fields.extend(module_fields(key, value));
    substitute(template, &fields)
}

/// Formats every GPU line with the platform's own field extractor and joins
/// them exactly like the default GPU value (`" / "`). The template applies
/// per line, so multi-GPU setups format each device independently.
pub fn format_gpu_list(gpus: &[String], formats: &HashMap<String, String>) -> String {
    let template = formats.get("gpu").map(String::as_str).unwrap_or("{value}");
    gpus.iter()
        .map(|line| {
            let mut fields = base_fields("gpu", line);
            fields.extend(crate::info::platform::gpu_fields(line));
            substitute(template, &fields)
        })
        .collect::<Vec<_>>()
        .join(" / ")
}

/// Formats the packages value. Beyond the universal fields, every manager in
/// the breakdown becomes a field named after it (`{pacman}`, `{aur}`, ...),
/// plus `{count}`/`{manager}` for the first entry and `{managers}` for the
/// joined manager names.
pub fn format_packages(
    value: &str,
    breakdown: &[(String, String)],
    formats: &HashMap<String, String>,
) -> String {
    let template = formats
        .get("packages")
        .map(String::as_str)
        .unwrap_or("{value}");
    let mut fields = base_fields("packages", value);
    for (cmd, count) in breakdown {
        fields.insert(cmd.clone(), count.clone());
    }
    if let Some((cmd, count)) = breakdown.first() {
        fields.insert("count".to_string(), count.clone());
        fields.insert("manager".to_string(), cmd.clone());
    }
    if !breakdown.is_empty() {
        fields.insert(
            "managers".to_string(),
            breakdown
                .iter()
                .map(|(c, _)| c.as_str())
                .collect::<Vec<_>>()
                .join(", "),
        );
    }
    substitute(template, &fields)
}

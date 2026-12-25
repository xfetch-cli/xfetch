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

use super::super::scope::Context;
use super::super::value::Value;

pub(super) fn resolve(tag: &str, context: &Context) -> String {
    let mut parts = tag.split('|');
    let key = parts.next().unwrap_or("").trim();
    let mut value = if key == "this" {
        context
            .this
            .clone()
            .map(Value::Text)
            .unwrap_or(Value::Text(String::new()))
    } else if key == "@index" {
        Value::Text(
            context
                .index
                .map(|index| index.to_string())
                .unwrap_or_default(),
        )
    } else {
        context
            .get(key)
            .cloned()
            .unwrap_or(Value::Text(String::new()))
    };

    for filter in parts {
        let filter = filter.trim();
        let (name, argument) = match filter.split_once(':') {
            Some((name, argument)) => (name.trim(), Some(argument.trim().trim_matches('"'))),
            None => (filter, None),
        };
        value = match name {
            "upper" => Value::Text(value.as_text().to_uppercase()),
            "lower" => Value::Text(value.as_text().to_lowercase()),
            "trim" => Value::Text(value.as_text().trim().to_string()),
            "count" => Value::Text(value.as_list().len().to_string()),
            "join" => Value::Text(value.as_list().join(argument.unwrap_or(", "))),
            "default" => {
                if value.as_text().is_empty() {
                    Value::Text(argument.unwrap_or("").to_string())
                } else {
                    value
                }
            }
            _ => value,
        };
    }

    value.as_text()
}

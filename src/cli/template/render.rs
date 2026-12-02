use super::parser::{Token, scan_block, tokenize};
use super::{Context, Value};

pub fn render(template: &str, context: &Context) -> String {
    render_tokens(&tokenize(template), context)
}

fn render_tokens(tokens: &[Token], context: &Context) -> String {
    let mut output = String::new();
    let mut index = 0usize;
    while index < tokens.len() {
        match &tokens[index] {
            Token::Text(text) => output.push_str(text),
            Token::Var(tag) => output.push_str(&resolve(tag, context)),
            Token::If(key) => {
                let (else_index, end_index) = scan_block(tokens, index + 1, "if");
                let true_end = else_index.unwrap_or(end_index);
                if context.truthy(key) {
                    output.push_str(&render_tokens(&tokens[index + 1..true_end], context));
                } else if let Some(else_index) = else_index {
                    output.push_str(&render_tokens(&tokens[else_index + 1..end_index], context));
                }
                index = end_index;
            }
            Token::Unless(key) => {
                let (else_index, end_index) = scan_block(tokens, index + 1, "unless");
                let true_end = else_index.unwrap_or(end_index);
                if !context.truthy(key) {
                    output.push_str(&render_tokens(&tokens[index + 1..true_end], context));
                } else if let Some(else_index) = else_index {
                    output.push_str(&render_tokens(&tokens[else_index + 1..end_index], context));
                }
                index = end_index;
            }
            Token::Each(key) => {
                let (else_index, end_index) = scan_block(tokens, index + 1, "each");
                let body_end = else_index.unwrap_or(end_index);
                let items = context.list(key);
                if items.is_empty() {
                    if let Some(else_index) = else_index {
                        output
                            .push_str(&render_tokens(&tokens[else_index + 1..end_index], context));
                    }
                } else {
                    for (item_index, item) in items.iter().enumerate() {
                        let child = context.child(item.clone(), item_index);
                        output.push_str(&render_tokens(&tokens[index + 1..body_end], &child));
                    }
                }
                index = end_index;
            }
            Token::Else | Token::EndIf | Token::EndUnless | Token::EndEach => {}
        }
        index += 1;
    }
    output
}

fn resolve(tag: &str, context: &Context) -> String {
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

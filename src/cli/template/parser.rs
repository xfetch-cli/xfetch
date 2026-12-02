#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Token {
    Text(String),
    Var(String),
    If(String),
    Unless(String),
    Each(String),
    Else,
    EndIf,
    EndUnless,
    EndEach,
}

pub fn keys(template: &str) -> Vec<String> {
    let mut keys = Vec::new();
    for token in tokenize(template) {
        let key = match token {
            Token::Var(tag) => tag.split('|').next().unwrap_or("").trim().to_string(),
            Token::If(key) | Token::Unless(key) | Token::Each(key) => key,
            _ => continue,
        };
        if !key.is_empty() && key != "this" && key != "@index" && !keys.contains(&key) {
            keys.push(key);
        }
    }
    keys
}

pub(super) fn tokenize(template: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        let text = &rest[..start];
        if !text.is_empty() {
            tokens.push(Token::Text(text.to_string()));
        }
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            tokens.push(Token::Text(rest[start..].to_string()));
            return tokens;
        };
        let tag = after[..end].trim();
        let token = if let Some(key) = tag.strip_prefix("#if ") {
            Some(Token::If(key.trim().to_string()))
        } else if let Some(key) = tag.strip_prefix("#unless ") {
            Some(Token::Unless(key.trim().to_string()))
        } else if let Some(key) = tag.strip_prefix("#each ") {
            Some(Token::Each(key.trim().to_string()))
        } else if tag == "else" {
            Some(Token::Else)
        } else if tag == "/if" {
            Some(Token::EndIf)
        } else if tag == "/unless" {
            Some(Token::EndUnless)
        } else if tag == "/each" {
            Some(Token::EndEach)
        } else if tag.starts_with('!') {
            None
        } else {
            Some(Token::Var(tag.to_string()))
        };
        if let Some(token) = token {
            tokens.push(token);
        }
        rest = &after[end + 2..];
    }
    if !rest.is_empty() {
        tokens.push(Token::Text(rest.to_string()));
    }
    tokens
}

pub(super) fn scan_block(
    tokens: &[Token],
    start: usize,
    kind: &'static str,
) -> (Option<usize>, usize) {
    let mut stack: Vec<&'static str> = vec![kind];
    let mut else_index = None;
    let mut index = start;
    while index < tokens.len() {
        match &tokens[index] {
            Token::If(_) => stack.push("if"),
            Token::Unless(_) => stack.push("unless"),
            Token::Each(_) => stack.push("each"),
            Token::EndIf => {
                if stack.last() == Some(&"if") {
                    stack.pop();
                    if stack.is_empty() {
                        return (else_index, index);
                    }
                }
            }
            Token::EndUnless => {
                if stack.last() == Some(&"unless") {
                    stack.pop();
                    if stack.is_empty() {
                        return (else_index, index);
                    }
                }
            }
            Token::EndEach => {
                if stack.last() == Some(&"each") {
                    stack.pop();
                    if stack.is_empty() {
                        return (else_index, index);
                    }
                }
            }
            Token::Else if stack.len() == 1 => else_index = Some(index),
            _ => {}
        }
        index += 1;
    }
    (else_index, tokens.len())
}

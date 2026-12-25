use super::token::Token;

pub(in crate::cli::template) fn tokenize(template: &str) -> Vec<Token> {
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

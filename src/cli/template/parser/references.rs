use super::token::Token;
use super::tokenizer::tokenize;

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

use super::token::Token;

pub(in crate::cli::template) fn scan_block(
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

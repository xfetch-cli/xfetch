#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::cli::template) enum Token {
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

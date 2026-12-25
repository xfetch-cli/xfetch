#[derive(Debug, Clone)]
pub enum Value {
    Text(String),
    List(Vec<String>),
}

impl Value {
    pub(super) fn as_text(&self) -> String {
        match self {
            Value::Text(text) => text.clone(),
            Value::List(items) => items.join(", "),
        }
    }

    pub(super) fn is_truthy(&self) -> bool {
        match self {
            Value::Text(text) => {
                let lower = text.trim().to_ascii_lowercase();
                !lower.is_empty() && !matches!(lower.as_str(), "false" | "0" | "unknown" | "n/a")
            }
            Value::List(items) => !items.is_empty(),
        }
    }

    pub(super) fn as_list(&self) -> Vec<String> {
        match self {
            Value::Text(text) if text.is_empty() => Vec::new(),
            Value::Text(text) => vec![text.clone()],
            Value::List(items) => items.clone(),
        }
    }
}

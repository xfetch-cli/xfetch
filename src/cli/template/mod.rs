use crate::cli::output::value_for_key;
use crate::config::Config;
use crate::info::Info;
use std::collections::BTreeMap;

mod parser;
mod render;

pub use parser::keys;
pub use render::render;

#[derive(Debug, Clone)]
pub enum Value {
    Text(String),
    List(Vec<String>),
}

impl Value {
    fn as_text(&self) -> String {
        match self {
            Value::Text(text) => text.clone(),
            Value::List(items) => items.join(", "),
        }
    }

    fn is_truthy(&self) -> bool {
        match self {
            Value::Text(text) => {
                let lower = text.trim().to_ascii_lowercase();
                !lower.is_empty() && !matches!(lower.as_str(), "false" | "0" | "unknown" | "n/a")
            }
            Value::List(items) => !items.is_empty(),
        }
    }

    fn as_list(&self) -> Vec<String> {
        match self {
            Value::Text(text) if text.is_empty() => Vec::new(),
            Value::Text(text) => vec![text.clone()],
            Value::List(items) => items.clone(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Context {
    values: BTreeMap<String, Value>,
    this: Option<String>,
    index: Option<usize>,
}

impl Context {
    pub fn new(values: BTreeMap<String, Value>) -> Self {
        Self {
            values,
            this: None,
            index: None,
        }
    }

    fn get(&self, key: &str) -> Option<&Value> {
        self.values.get(key)
    }

    fn truthy(&self, key: &str) -> bool {
        self.get(key).is_some_and(Value::is_truthy)
    }

    fn list(&self, key: &str) -> Vec<String> {
        self.get(key).map(Value::as_list).unwrap_or_default()
    }

    fn child(&self, item: String, index: usize) -> Self {
        let mut child = self.clone();
        child.this = Some(item);
        child.index = Some(index);
        child
    }
}

pub fn context(info: &Info, config: &Config, keys: &[String]) -> Context {
    let mut values = BTreeMap::new();
    for key in keys {
        let value = match key.as_str() {
            "gpu" => Value::List(info.gpu.clone()),
            "disks" => Value::List(info.disks.clone()),
            "packages_breakdown" => Value::List(
                info.packages_breakdown
                    .iter()
                    .map(|(manager, count)| format!("{manager}={count}"))
                    .collect(),
            ),
            key if key.starts_with("plugin:") => {
                Value::List(info.plugin_info.get(key).cloned().unwrap_or_default())
            }
            _ => Value::Text(value_for_key(info, config, key).unwrap_or_default()),
        };
        values.insert(key.clone(), value);
    }
    Context::new(values)
}

#[cfg(test)]
mod tests;

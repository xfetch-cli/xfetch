use crate::cli::output::value_for_key;
use crate::config::Config;
use crate::info::Info;
use std::collections::BTreeMap;

use super::value::Value;

#[derive(Debug, Clone, Default)]
pub struct Context {
    values: BTreeMap<String, Value>,
    pub(super) this: Option<String>,
    pub(super) index: Option<usize>,
}

impl Context {
    pub fn new(values: BTreeMap<String, Value>) -> Self {
        Self {
            values,
            this: None,
            index: None,
        }
    }

    pub(super) fn get(&self, key: &str) -> Option<&Value> {
        self.values.get(key)
    }

    pub(super) fn truthy(&self, key: &str) -> bool {
        self.get(key).is_some_and(Value::is_truthy)
    }

    pub(super) fn list(&self, key: &str) -> Vec<String> {
        self.get(key).map(Value::as_list).unwrap_or_default()
    }

    pub(super) fn child(&self, item: String, index: usize) -> Self {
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

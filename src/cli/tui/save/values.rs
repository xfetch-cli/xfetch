use crate::config::ModuleConfig;
use serde_json::Value;

pub(super) fn modules_value(modules: &[ModuleConfig]) -> Value {
    Value::Array(modules.iter().map(module_value).collect())
}

pub(super) fn strings_value(values: &[String]) -> Value {
    Value::Array(values.iter().cloned().map(Value::String).collect())
}

fn module_value(module: &ModuleConfig) -> Value {
    match module {
        ModuleConfig::Simple(key) => Value::String(key.clone()),
        ModuleConfig::Group { title, modules } => serde_json::json!({
            "type": "group",
            "title": title,
            "modules": modules.iter().map(module_value).collect::<Vec<_>>(),
        }),
    }
}

use std::collections::BTreeMap;

use xfetch_layer_api::LayerOperation;

pub(super) fn current_dir() -> Option<String> {
    std::env::current_dir()
        .ok()
        .map(|path| path.display().to_string())
}

pub(super) fn layer_env(
    layer: &str,
    operation: LayerOperation,
    command: &str,
) -> BTreeMap<String, String> {
    let mut env = BTreeMap::new();
    env.insert("XFETCH_LAYER".to_string(), layer.to_string());
    env.insert(
        "XFETCH_LAYER_OPERATION".to_string(),
        operation.as_str().to_string(),
    );
    if !command.is_empty() {
        env.insert("XFETCH_LAYER_COMMAND".to_string(), command.to_string());
    }
    env.insert(
        "XFETCH_VERSION".to_string(),
        env!("CARGO_PKG_VERSION").to_string(),
    );
    env
}

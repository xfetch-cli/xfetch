use serde_json::Value;

pub(super) fn deep_merge(base: &mut Value, overlay: &Value) {
    match (base, overlay) {
        (Value::Object(base), Value::Object(overlay)) => {
            for (key, value) in overlay {
                if let Some(existing) = base.get_mut(key) {
                    deep_merge(existing, value);
                } else {
                    base.insert(key.clone(), value.clone());
                }
            }
        }
        (Value::String(base_str), Value::String(overlay_str))
            if overlay_str.is_empty() && !base_str.is_empty() =>
        {
            // Don't replace a non-empty string with an empty one
        }
        (base, overlay) => *base = overlay.clone(),
    }
}

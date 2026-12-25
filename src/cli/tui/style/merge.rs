use std::collections::HashMap;

pub(super) fn merge_overrides(
    target: &mut HashMap<String, String>,
    base: &HashMap<String, String>,
    current: &HashMap<String, String>,
) {
    for key in base.keys() {
        if !current.contains_key(key) {
            target.remove(key);
        }
    }
    for (key, value) in current {
        if base.get(key) != Some(value) {
            target.insert(key.clone(), value.clone());
        }
    }
}

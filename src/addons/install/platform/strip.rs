pub(super) fn strip(is_layer: bool, name: String) -> String {
    if is_layer {
        for triple in crate::addons::prebuilt::host_target_keys() {
            if let Some(stripped) = name.strip_suffix(&format!("-{triple}"))
                && !stripped.is_empty()
            {
                return stripped.to_string();
            }
        }
    }
    name
}

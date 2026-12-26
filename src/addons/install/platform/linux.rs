use super::strip::strip;

pub(crate) fn strip_target_suffix(is_layer: bool, name: String) -> String {
    strip(is_layer, name)
}

pub(crate) fn strip_url_target_suffix(is_layer: bool, name: String) -> String {
    strip(is_layer, name)
}

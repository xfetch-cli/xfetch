use crate::error::XFetchError;
use serde_json::Value;

pub(crate) fn set_path(root: &mut Value, key: &str, value: Value) -> Result<(), XFetchError> {
    let segments = crate::cli::jsonc_edit::parse_path(key);
    if segments.is_empty() {
        return Err(XFetchError::Usage("empty config key".to_string()));
    }
    set_path_segments(root, &segments, value)
}

fn set_path_segments(
    current: &mut Value,
    segments: &[crate::cli::jsonc_edit::Segment],
    value: Value,
) -> Result<(), XFetchError> {
    use crate::cli::jsonc_edit::Segment;
    if segments.is_empty() {
        *current = value;
        return Ok(());
    }

    match &segments[0] {
        Segment::Key(name) => {
            if !current.is_object() {
                *current = Value::Object(serde_json::Map::new());
            }
            let object = current.as_object_mut().expect("object just ensured");
            let entry = object.entry(name.clone()).or_insert(Value::Null);
            set_path_segments(entry, &segments[1..], value)
        }
        Segment::Index(index) => {
            if !current.is_array() {
                *current = Value::Array(Vec::new());
            }
            let items = current.as_array_mut().expect("array just ensured");
            if *index > items.len() {
                return Err(XFetchError::Usage(format!(
                    "array index {index} is out of range (length {})",
                    items.len()
                )));
            }
            if *index == items.len() {
                items.push(Value::Null);
            }
            set_path_segments(&mut items[*index], &segments[1..], value)
        }
    }
}

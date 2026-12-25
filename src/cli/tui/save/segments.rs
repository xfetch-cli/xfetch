use crate::cli::jsonc_edit::Segment;
use serde_json::Value;

pub(super) fn set_path_segments(
    current: &mut Value,
    segments: &[Segment],
    value: Value,
) -> Result<(), String> {
    let Some((segment, rest)) = segments.split_first() else {
        *current = value;
        return Ok(());
    };
    match segment {
        Segment::Key(name) => {
            if !current.is_object() {
                *current = Value::Object(serde_json::Map::new());
            }
            let object = current.as_object_mut().expect("object just ensured");
            let entry = object.entry(name.clone()).or_insert(Value::Null);
            set_path_segments(entry, rest, value)
        }
        Segment::Index(index) => {
            if !current.is_array() {
                *current = Value::Array(Vec::new());
            }
            let items = current.as_array_mut().expect("array just ensured");
            if *index > items.len() {
                return Err(format!(
                    "array index {index} is out of range (length {})",
                    items.len()
                ));
            }
            if *index == items.len() {
                items.push(Value::Null);
            }
            set_path_segments(&mut items[*index], rest, value)
        }
    }
}

use crate::error::XFetchError;
use serde_json::Value;

pub(crate) fn remove_path(
    root: &mut Value,
    segments: &[crate::cli::jsonc_edit::Segment],
) -> Result<(), XFetchError> {
    use crate::cli::jsonc_edit::Segment;
    if segments.is_empty() {
        return Err(XFetchError::Usage("empty config key".to_string()));
    }

    let mut current = root;
    for segment in &segments[..segments.len() - 1] {
        current = match (current, segment) {
            (Value::Object(map), Segment::Key(key)) => map.get_mut(key).ok_or_else(|| {
                XFetchError::NotFound(format!("config key '{}' was not found", key))
            })?,
            (Value::Array(items), Segment::Index(index)) => {
                items.get_mut(*index).ok_or_else(|| {
                    XFetchError::NotFound(format!("array index {index} was not found"))
                })?
            }
            _ => {
                return Err(XFetchError::NotFound(
                    "config path was not found".to_string(),
                ));
            }
        };
    }

    match (current, segments.last().expect("checked above")) {
        (Value::Object(map), Segment::Key(key)) => map
            .remove(key)
            .map(|_| ())
            .ok_or_else(|| XFetchError::NotFound(format!("config key '{}' was not found", key))),
        (Value::Array(items), Segment::Index(index)) => {
            if *index < items.len() {
                items.remove(*index);
                Ok(())
            } else {
                Err(XFetchError::NotFound(format!(
                    "array index {index} was not found"
                )))
            }
        }
        _ => Err(XFetchError::NotFound(
            "config path was not found".to_string(),
        )),
    }
}

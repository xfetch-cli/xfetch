use super::parser::Parser;
use super::path::Segment;

pub fn insert_object_key_preserving(
    text: &str,
    path: &[Segment],
    new_value: &str,
) -> Option<String> {
    let (last, parent_path) = path.split_last()?;
    let Segment::Key(key) = last else {
        return None;
    };
    let mut parser = Parser::new(text);
    let span = parser.find(parent_path)?;
    let slice = text.get(span.clone())?;
    let value: serde_json::Value = crate::config::parse_jsonc_str_strict(slice).ok()?;
    let object = value.as_object()?;
    if object.contains_key(key) {
        return None;
    }
    if text.as_bytes().get(span.end.checked_sub(1)?) != Some(&b'}') {
        return None;
    }
    let key = serde_json::to_string(key).ok()?;
    let insertion = format!(
        "{}\n  {key}: {new_value}",
        if object.is_empty() { "" } else { "," }
    );
    let position = span.end - 1;
    let mut output = String::with_capacity(text.len() + insertion.len());
    output.push_str(&text[..position]);
    output.push_str(&insertion);
    output.push_str(&text[position..]);
    Some(output)
}

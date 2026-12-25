use super::parser::Parser;
use super::path::Segment;

pub fn replace_value_preserving(text: &str, path: &[Segment], new_value: &str) -> Option<String> {
    let mut parser = Parser::new(text);
    let span = parser.find(path)?;
    let mut output = String::with_capacity(text.len() + new_value.len());
    output.push_str(&text[..span.start]);
    output.push_str(new_value);
    output.push_str(&text[span.end..]);
    Some(output)
}

pub fn replace_array_preserving(
    text: &str,
    path: &[Segment],
    new_value: &serde_json::Value,
) -> Option<String> {
    let array = new_value.as_array()?;
    let mut parser = Parser::new(text);
    let span = parser.find(path)?;
    let slice = text.get(span.clone())?;
    let mut array_parser = Parser::new(slice);
    let spans = array_parser.find_array_elements()?;
    let old_values: Option<Vec<serde_json::Value>> = spans
        .iter()
        .map(|element| crate::config::parse_jsonc_str_strict(&slice[element.clone()]).ok())
        .collect();
    let old_values = old_values?;
    if old_values.len() == array.len() {
        let mut updated = String::with_capacity(slice.len() + array.len() * 8);
        let mut last = 0;
        for (element, value) in spans.iter().zip(array) {
            updated.push_str(&slice[last..element.start]);
            updated.push_str(&serde_json::to_string(value).ok()?);
            last = element.end;
        }
        updated.push_str(&slice[last..]);
        let mut output = String::with_capacity(text.len() + updated.len());
        output.push_str(&text[..span.start]);
        output.push_str(&updated);
        output.push_str(&text[span.end..]);
        return Some(output);
    }
    if old_values.len() < array.len() && old_values == array[..old_values.len()] {
        let mut insertion = String::new();
        let position = spans.last().map(|element| element.end).unwrap_or(1);
        for value in &array[old_values.len()..] {
            if spans.is_empty() && insertion.is_empty() {
                insertion.push_str("\n    ");
            } else {
                insertion.push_str(",\n    ");
            }
            insertion.push_str(&serde_json::to_string(value).ok()?);
        }
        let mut updated = String::with_capacity(slice.len() + insertion.len());
        updated.push_str(&slice[..position]);
        updated.push_str(&insertion);
        updated.push_str(&slice[position..]);
        let mut output = String::with_capacity(text.len() + updated.len());
        output.push_str(&text[..span.start]);
        output.push_str(&updated);
        output.push_str(&text[span.end..]);
        return Some(output);
    }
    let encoded = serde_json::to_string(array).ok()?;
    let mut output = String::with_capacity(text.len() + encoded.len());
    output.push_str(&text[..span.start]);
    output.push_str(&encoded);
    output.push_str(&text[span.end..]);
    Some(output)
}

use super::super::*;
use std::collections::HashMap;

fn fields(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

// Substitute known and unknown fields.
#[test]
fn test_substitute_known_and_unknown_fields() {
    let f = fields(&[("value", "v1"), ("cores", "4")]);
    assert_eq!(substitute("{value}", &f), "v1");
    assert_eq!(substitute("{cores} núcleos", &f), "4 núcleos");
    assert_eq!(substitute("x {nope} y", &f), "x  y");
    assert_eq!(substitute("{cores}{cores}", &f), "44");
}

// Substitute literal braces.
#[test]
fn test_substitute_literal_braces() {
    let f = fields(&[]);
    assert_eq!(substitute("{{value}}", &f), "{value}");
    assert_eq!(substitute("a }} b", &f), "a } b");
    assert_eq!(substitute("{", &f), "{");
    assert_eq!(substitute("}", &f), "}");
    assert_eq!(substitute("unclosed {field", &f), "unclosed {field");
}

// Substitute trims field names.
#[test]
fn test_substitute_trims_field_names() {
    let f = fields(&[("value", "v")]);
    assert_eq!(substitute("{ value }", &f), "v");
}

use super::*;

// Menu has six top level fields.
#[test]
fn menu_has_nine_top_level_fields() {
    assert_eq!(FIELDS.len(), 9);
    assert_eq!(FIELDS[4], Field::Modules);
    assert_eq!(FIELDS[5], Field::Share);
}

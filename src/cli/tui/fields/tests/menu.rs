use super::super::*;

// The main menu exposes every editable family.
#[test]
fn menu_lists_all_top_level_fields() {
    assert_eq!(FIELDS.len(), 15);
    assert_eq!(FIELDS[4], Field::PreviewAddons);
    assert_eq!(FIELDS[5], Field::Modules);
    assert_eq!(FIELDS[10], Field::Commands);
    assert_eq!(FIELDS[11], Field::Layers);
}

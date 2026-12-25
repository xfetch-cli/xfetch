use super::super::*;
use crate::config::Config;
use serde_json::Value;

// Only dirty fields are applied and offered to the save step.
#[test]
fn extras_only_include_dirty_changed_fields() {
    let base = Config::default();
    let mut draft = ConfigDraft::new(&base);
    assert!(draft.extras(&base).is_empty());
    draft.set_logo_text(LogoField::Width, "10").unwrap();
    draft.set_logo_text(LogoField::Width, "").unwrap();
    draft
        .set_advanced_text(AdvancedField::FooterText, "hi")
        .unwrap();
    let extras = draft.extras(&base);
    assert_eq!(
        extras,
        vec![("footer_text", Value::String("hi".to_string()))]
    );
}

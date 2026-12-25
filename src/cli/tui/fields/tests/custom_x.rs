use super::super::*;
use crate::config::Config;
use crate::ui::custom_x::CustomXWidth;
use serde_json::Value;

// custom_x scalar, width and line-list fields round-trip.
#[test]
fn custom_x_fields_round_trip() {
    let mut draft = ConfigDraft::new(&Config::default());
    draft
        .set_custom_x_text(CustomXField::Top, "╭{fill}╮")
        .unwrap();
    draft
        .set_custom_x_text(CustomXField::Width, "full")
        .unwrap();
    draft.set_custom_x_text(CustomXField::Padding, "3").unwrap();
    draft
        .set_custom_x_text(CustomXField::HeaderLines, r#"["one","two"]"#)
        .unwrap();
    draft
        .set_custom_x_text(CustomXField::ModuleTop, "├{fill}┤")
        .unwrap();

    let mut config = Config::default();
    draft.apply(&mut config);
    let custom = config.custom_x.unwrap();
    assert_eq!(custom.top.as_deref(), Some("╭{fill}╮"));
    assert!(matches!(custom.width, Some(CustomXWidth::Mode(ref mode)) if mode == "full"));
    assert_eq!(custom.padding, Some(3));
    assert_eq!(custom.header_lines, vec!["one", "two"]);
    assert_eq!(custom.module_top.as_deref(), Some("├{fill}┤"));
}

// custom_x edits are offered as precise nested keys.
#[test]
fn custom_x_extras_use_nested_keys() {
    let base = Config::default();
    let mut draft = ConfigDraft::new(&base);
    draft.set_custom_x_text(CustomXField::Top, "top").unwrap();
    let extras = draft.extras(&base);
    assert_eq!(
        extras,
        vec![("custom_x.top", Value::String("top".to_string()))]
    );
}

// Invalid line lists are rejected before touching the config.
#[test]
fn custom_x_line_lists_require_json_arrays() {
    let mut draft = ConfigDraft::new(&Config::default());
    assert!(
        draft
            .set_custom_x_text(CustomXField::FooterLines, "one,two")
            .is_err()
    );
}

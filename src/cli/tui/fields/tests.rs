use super::*;
use crate::config::Config;
use crate::ui::custom_x::CustomXWidth;
use serde_json::Value;

// The main menu exposes every editable family.
#[test]
fn menu_lists_all_top_level_fields() {
    assert_eq!(FIELDS.len(), 15);
    assert_eq!(FIELDS[4], Field::PreviewAddons);
    assert_eq!(FIELDS[5], Field::Modules);
    assert_eq!(FIELDS[10], Field::Commands);
    assert_eq!(FIELDS[11], Field::Layers);
}

// Advanced scalar fields round-trip through the draft.
#[test]
fn advanced_fields_round_trip() {
    let mut draft = ConfigDraft::new(&Config::default());
    draft
        .set_advanced_text(AdvancedField::PaletteStyle, "circles")
        .unwrap();
    draft
        .set_advanced_text(AdvancedField::KeyWidth, "12")
        .unwrap();
    draft
        .set_advanced_text(AdvancedField::FooterText, "bye")
        .unwrap();
    draft
        .set_advanced_text(AdvancedField::OsWslStyle, "minimal")
        .unwrap();
    draft
        .set_advanced_text(AdvancedField::Daemon, "on")
        .unwrap();
    draft
        .set_advanced_text(AdvancedField::DaemonLive, "on")
        .unwrap();
    draft
        .set_advanced_text(AdvancedField::DisableIpFetching, "on")
        .unwrap();
    draft
        .set_advanced_text(AdvancedField::DisableCache, "off")
        .unwrap();

    let mut config = Config::default();
    draft.apply(&mut config);
    assert_eq!(config.palette_style.as_deref(), Some("circles"));
    assert_eq!(config.key_width, Some(12));
    assert_eq!(config.footer_text.as_deref(), Some("bye"));
    assert_eq!(config.os_wsl_style.as_deref(), Some("minimal"));
    assert!(config.daemon);
    assert!(config.daemon_live);
    assert_eq!(config.disable_ip_fetching, Some(true));
    assert_eq!(config.disable_cache, Some(false));
}

// Empty optional values clear the field and invalid numbers are rejected.
#[test]
fn advanced_validation_and_clearing() {
    let mut draft = ConfigDraft::new(&Config::default());
    draft
        .set_advanced_text(AdvancedField::KeyWidth, "8")
        .unwrap();
    draft
        .set_advanced_text(AdvancedField::KeyWidth, "")
        .unwrap();
    assert_eq!(draft.advanced_text(AdvancedField::KeyWidth), "");
    assert!(
        draft
            .set_advanced_text(AdvancedField::KeyWidth, "wide")
            .is_err()
    );
    assert!(
        draft
            .set_advanced_text(AdvancedField::Daemon, "maybe")
            .is_err()
    );
}

// Tri-state toggles cycle auto -> on -> off.
#[test]
fn tri_state_cycles() {
    let mut draft = ConfigDraft::new(&Config::default());
    assert_eq!(draft.advanced_text(AdvancedField::DisableCache), "auto");
    draft.cycle_advanced(AdvancedField::DisableCache, 1);
    assert_eq!(draft.advanced_text(AdvancedField::DisableCache), "on");
    draft.cycle_advanced(AdvancedField::DisableCache, 1);
    assert_eq!(draft.advanced_text(AdvancedField::DisableCache), "off");
    draft.cycle_advanced(AdvancedField::DisableCache, 1);
    assert_eq!(draft.advanced_text(AdvancedField::DisableCache), "auto");
}

// Logo paths, dimensions and transport round-trip.
#[test]
fn logo_fields_round_trip() {
    let mut draft = ConfigDraft::new(&Config::default());
    draft
        .set_logo_text(LogoField::Path, "/tmp/logo.png")
        .unwrap();
    draft
        .set_logo_text(LogoField::Ascii, "/tmp/logo.txt")
        .unwrap();
    draft.set_logo_text(LogoField::Width, "30").unwrap();
    draft.set_logo_text(LogoField::Height, "20").unwrap();
    draft.set_logo_text(LogoField::Gap, "4").unwrap();
    draft.set_logo_text(LogoField::Padding, "2").unwrap();
    draft.set_logo_text(LogoField::Type, "image").unwrap();
    draft
        .set_logo_text(LogoField::KittyTransfer, "file")
        .unwrap();

    let mut config = Config::default();
    draft.apply(&mut config);
    assert_eq!(config.logo_path.as_deref(), Some("/tmp/logo.png"));
    assert_eq!(config.ascii.as_deref(), Some("/tmp/logo.txt"));
    assert_eq!(config.logo_width, Some(30));
    assert_eq!(config.logo_height, Some(20));
    assert_eq!(config.logo_gap, Some(4));
    assert_eq!(config.logo_padding, Some(2));
    assert_eq!(config.logo_type.as_deref(), Some("image"));
    assert_eq!(config.logo_kitty_transfer.as_deref(), Some("file"));
}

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

// New advanced daemon/header fields round-trip through the draft.
#[test]
fn new_advanced_fields_round_trip() {
    let mut draft = ConfigDraft::new(&Config::default());
    draft
        .set_advanced_text(AdvancedField::HeaderIcons, r#"["a","b"]"#)
        .unwrap();
    draft
        .set_advanced_text(AdvancedField::DaemonMinRows, "9")
        .unwrap();
    draft
        .set_advanced_text(AdvancedField::DaemonLiveRefresh, "4")
        .unwrap();
    draft
        .set_advanced_text(AdvancedField::DaemonLiveModules, r#"["cpu","memory"]"#)
        .unwrap();
    draft
        .set_advanced_text(AdvancedField::DaemonLiveReload, "on")
        .unwrap();
    let mut config = Config::default();
    draft.apply(&mut config);
    assert_eq!(
        config.header_icons,
        Some(vec!["a".to_string(), "b".to_string()])
    );
    assert_eq!(config.daemon_min_rows, Some(9));
    assert_eq!(config.daemon_live_refresh, Some(4));
    assert_eq!(
        config.daemon_live_modules,
        Some(vec!["cpu".to_string(), "memory".to_string()])
    );
    assert!(config.daemon_live_reload);
    draft
        .set_advanced_text(AdvancedField::HeaderIcons, "")
        .unwrap();
    draft
        .set_advanced_text(AdvancedField::DaemonLiveModules, "")
        .unwrap();
    let mut cleared = config.clone();
    draft.apply(&mut cleared);
    assert!(cleared.header_icons.is_none());
    assert!(cleared.daemon_live_modules.is_none());
}

// Logo color/kitty fields round-trip and clear correctly.
#[test]
fn logo_color_and_kitty_fields_round_trip() {
    let mut draft = ConfigDraft::new(&Config::default());
    draft.set_logo_text(LogoField::Color, "Cyan").unwrap();
    draft
        .set_logo_text(LogoField::Colors, r#"["Red","Blue"]"#)
        .unwrap();
    assert_eq!(draft.logo_text(LogoField::Kitty), "auto");
    draft.set_logo_text(LogoField::Kitty, "off").unwrap();
    let mut config = Config::default();
    draft.apply(&mut config);
    assert_eq!(config.logo_color.as_deref(), Some("Cyan"));
    assert_eq!(
        config.logo_colors,
        Some(vec!["Red".to_string(), "Blue".to_string()])
    );
    assert_eq!(config.logo_kitty, Some(false));
    draft.set_logo_text(LogoField::Color, "").unwrap();
    draft.set_logo_text(LogoField::Colors, "").unwrap();
    draft.set_logo_text(LogoField::Kitty, "auto").unwrap();
    let mut cleared = config.clone();
    draft.apply(&mut cleared);
    assert!(cleared.logo_color.is_none());
    assert!(cleared.logo_colors.is_none());
    assert!(cleared.logo_kitty.is_none());
}

// Editor supports cursor movement, UTF-8 deletion, undo/redo and paste.
#[test]
fn editor_cursor_editing_and_paste() {
    let mut editor = Editor::new(EditorTarget::Logo(LogoField::Color), "ab".to_string());
    editor.move_left();
    editor.insert_char('ñ');
    assert_eq!(editor.buffer, "añb");
    assert_eq!(editor.cursor, 2);
    editor.backspace();
    assert_eq!(editor.buffer, "ab");
    editor.undo();
    assert_eq!(editor.buffer, "añb");
    editor.redo();
    assert_eq!(editor.buffer, "ab");
    editor.end();
    editor.insert_str("line1\nline2");
    assert_eq!(editor.buffer, "abline1 line2");
    assert_eq!(editor.cursor, 13);
    editor.home();
    assert_eq!(editor.cursor, 0);
    editor.end();
    assert_eq!(editor.cursor, 13);
    editor.delete_word_back();
    assert_eq!(editor.buffer, "abline1 ");
    editor.home();
    editor.insert_char('X');
    assert_eq!(editor.buffer, "Xabline1 ");
    editor.kill_to_start();
    assert_eq!(editor.buffer, "abline1 ");
    assert_eq!(editor.cursor, 0);
    let display = editor.display("label", 30);
    assert!(display.contains('▏'));
}

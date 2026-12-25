use super::super::*;
use crate::config::Config;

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

use super::super::*;
use crate::config::Config;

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

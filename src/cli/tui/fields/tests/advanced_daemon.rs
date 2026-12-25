use super::super::*;
use crate::config::Config;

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

use super::*;

// Effect binary name.
#[test]
fn test_effect_binary_name() {
    let name = effect_binary_name("decrypt");
    if cfg!(target_os = "windows") {
        assert_eq!(name, "xfetch-effect-decrypt.exe");
    } else {
        assert_eq!(name, "xfetch-effect-decrypt");
    }
}

// Receipts and backups are not effects.
#[test]
fn test_receipts_and_backups_are_not_effects() {
    assert_eq!(
        extract_effect_name(Path::new("xfetch-effect-decrypt.install.json")),
        None
    );
    assert_eq!(
        extract_effect_name(Path::new("xfetch-effect-decrypt.bak")),
        None
    );
}

// Find missing effect returns none.
#[test]
fn test_find_missing_effect_returns_none() {
    assert!(find_effect_binary("definitely_not_an_effect_xyz").is_none());
}

// Run effect missing binary errors.
#[test]
fn test_run_effect_missing_binary_errors() {
    let config = EffectConfig {
        plugin: Some("definitely_not_an_effect_xyz".to_string()),
        ..EffectConfig::default()
    };
    assert!(run_effect(&config, &["a".to_string()]).is_err());
}

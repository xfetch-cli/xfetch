use super::*;

// Known keys and patterns.
#[test]
fn known_keys_and_patterns() {
    assert!(is_known("os"));
    assert!(is_known("packages:pacman"));
    assert!(is_known("plugin:banner"));
    assert!(!is_known("packages:"));
    assert!(!is_known("plugin:"));
    assert!(!is_known("nope"));
}

// Registry keys are unique.
#[test]
fn registry_keys_are_unique() {
    let mut keys: Vec<&str> = MODULES.iter().map(|info| info.key).collect();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), MODULES.len());
}

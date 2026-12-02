use super::*;

// Linux live modules non empty.
#[test]
fn test_linux_live_modules_non_empty() {
    let policy = live_policy();
    assert!(!policy.modules.is_empty());
    assert!(policy.default_refresh_secs > 0);
}

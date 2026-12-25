use super::super::*;
use std::time::Duration;

// Guest timeout defaults and disables.
#[test]
fn test_guest_timeout_defaults_and_disables() {
    assert_eq!(
        guest_timeout(None),
        Some(Duration::from_secs(DEFAULT_GUEST_TIMEOUT_SECS))
    );
    assert_eq!(guest_timeout(Some(0)), None);
    assert_eq!(guest_timeout(Some(5)), Some(Duration::from_secs(5)));
}

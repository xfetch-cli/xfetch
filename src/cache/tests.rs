use super::*;
use std::sync::Mutex;

static MTX: Mutex<()> = Mutex::new(());
fn lock() -> std::sync::MutexGuard<'static, ()> {
    MTX.lock().unwrap_or_else(|e| e.into_inner())
}

// Cache set get.
#[test]
fn test_cache_set_get() {
    let _l = lock();
    let _ = clean();
    set("tsg_key", "tsg_value");
    let result = get("tsg_key", Duration::from_secs(60));
    assert_eq!(result, Some("tsg_value".to_string()));
    let _ = clean();
}

// Cache expired.
#[test]
fn test_cache_expired() {
    let _l = lock();
    let _ = clean();
    set("te_key", "te_value");
    let result = get("te_key", Duration::from_secs(0));
    assert_eq!(result, None);
    let _ = clean();
}

// Cache missing.
#[test]
fn test_cache_missing() {
    let _l = lock();
    let _ = clean();
    let result = get("missing_key", Duration::from_secs(60));
    assert_eq!(result, None);
}

// Clean.
#[test]
fn test_clean() {
    let _l = lock();
    let _ = clean();
    set("tc_key", "tc_value");
    assert!(clean().is_ok());
    let result = get("tc_key", Duration::from_secs(60));
    assert_eq!(result, None);
}

// Oversize values are ignored.
#[test]
fn oversize_values_are_ignored() {
    let _l = lock();
    let _ = clean();
    let big = "x".repeat(MAX_VALUE_BYTES + 1);
    set("big", &big);
    assert_eq!(get("big", Duration::from_secs(60)), None);
    let _ = clean();
}

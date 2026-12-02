use super::*;

// Deadline rounds up to ticks.
#[test]
fn deadline_rounds_up_to_ticks() {
    assert_eq!(deadline_ticks(Duration::from_millis(1)), 2);
    assert_eq!(deadline_ticks(Duration::from_millis(10)), 2);
    assert_eq!(deadline_ticks(Duration::from_millis(11)), 3);
    assert_eq!(deadline_ticks(Duration::from_secs(30)), 3001);
}

// Engine is shared.
#[test]
fn engine_is_shared() {
    let first = engine();
    let second = engine();
    assert!(std::ptr::eq(first, second));
}

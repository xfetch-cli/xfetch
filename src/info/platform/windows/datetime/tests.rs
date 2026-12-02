use super::*;

// Get datetime info.
#[test]
fn test_get_datetime_info() {
    let dt = get_datetime_info();
    assert!(
        dt.len() >= 10,
        "datetime should be at least YYYY-MM-DD: got '{}'",
        dt
    );
}

// Get datetime info is zero padded.
#[test]
fn test_get_datetime_info_is_zero_padded() {
    let dt = get_datetime_info();
    let (date, clock) = dt.split_once(' ').expect("date and time split");
    assert_eq!(date.len(), 10, "date '{}' should be YYYY-MM-DD", date);
    assert_eq!(clock.len(), 8, "clock '{}' should be HH:MM:SS", clock);
}

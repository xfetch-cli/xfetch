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

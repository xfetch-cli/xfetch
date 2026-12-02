use super::*;

// Get user info.
#[test]
fn test_get_user_info() {
    let user = get_user_info();
    assert!(!user.is_empty(), "user info should not be empty");
    let expected = env::var("USER")
        .or_else(|_| env::var("USERNAME"))
        .unwrap_or_else(|_| "Unknown".to_string());
    assert_eq!(user, expected);
}

// Get desktop not empty.
#[test]
fn test_get_desktop_not_empty() {
    let de = get_desktop_info();
    assert!(!de.is_empty(), "desktop info should not be empty");
}

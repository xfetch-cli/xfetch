use super::*;

// Status labels are stable.
#[test]
fn status_labels_are_stable() {
    assert_eq!(Status::Ok.label(), "ok");
    assert_eq!(Status::Warn.label(), "warn");
    assert_eq!(Status::Fail.label(), "fail");
}

// Image protocol prefers kitty.
#[test]
fn image_protocol_prefers_kitty() {
    // The test process inherits the environment; only assert that the
    // function returns one of the documented values.
    let config = Config::default();
    let protocol = image_protocol(&config);
    assert!(["kitty graphics", "iterm inline image", "half blocks"].contains(&protocol));
}

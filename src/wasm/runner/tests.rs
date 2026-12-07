use super::*;

// Guest kind labels are stable.
#[test]
fn guest_kind_labels_are_stable() {
    assert_eq!(GuestKind::Plugin.as_str(), "plugin");
    assert_eq!(GuestKind::Effect.as_str(), "effect");
    assert_eq!(GuestKind::Extension.as_str(), "extension");
    assert_eq!(GuestKind::Command.as_str(), "command");
    assert_eq!(GuestKind::Layer.as_str(), "layer");
}

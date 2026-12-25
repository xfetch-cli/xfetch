use super::super::console::event_name;

// Event name is namespaced and null terminated.
#[test]
fn test_event_name_is_namespaced_and_null_terminated() {
    let name = event_name(4321);
    let text = String::from_utf16_lossy(&name[..name.len() - 1]);
    assert_eq!(text, "Local\\xfetch-daemon-4321");
    assert_eq!(*name.last().unwrap(), 0);
}

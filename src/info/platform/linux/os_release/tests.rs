use super::*;

// Parse os release.
#[test]
fn test_parse_os_release() {
    let (id, like) =
        parse_os_release("NAME=\"Ubuntu\"\nID=ubuntu\nID_LIKE=debian\nVERSION_ID=\"24.04\"\n");
    assert_eq!(id, "ubuntu");
    assert_eq!(like, vec!["debian"]);

    let (id, like) = parse_os_release("ID=\"Linux Mint\"\nID_LIKE=\"ubuntu debian\"\n");
    assert_eq!(id, "linux mint");
    assert_eq!(like, vec!["ubuntu", "debian"]);

    let (id, _) = parse_os_release("");
    assert_eq!(id, "linux");
}

// Detect on current system.
#[test]
fn test_detect_on_current_system() {
    let (id, like) = detect_os_ids();
    assert!(!id.is_empty());
    assert!(like.iter().all(|l| !l.is_empty()));
}

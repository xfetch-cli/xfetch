use super::*;

#[test]
fn formats_hypervisor_and_container() {
    let info = VirtualizationInfo {
        hypervisor: Some("QEMU/KVM".to_string()),
        container: Some("Docker".to_string()),
    };
    assert_eq!(
        format_info(&info),
        "hypervisor: QEMU/KVM · container: Docker"
    );
}

#[test]
fn formats_none_and_sanitizes() {
    assert_eq!(format_info(&VirtualizationInfo::default()), "none");
    let info = VirtualizationInfo {
        hypervisor: Some("bad\x1bname".to_string()),
        container: None,
    };
    assert_eq!(format_info(&info), "hypervisor: bad?name");
}

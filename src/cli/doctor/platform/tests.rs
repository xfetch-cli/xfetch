use super::*;

// Platform info has os and arch.
#[test]
fn platform_info_has_os_and_arch() {
    let info = collect();
    assert!(!info.os.is_empty());
    assert!(!info.arch.is_empty());
}

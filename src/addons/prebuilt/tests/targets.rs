use super::super::executable::looks_like_executable;
use super::super::targets::{host_target_keys, host_triple};

// Host target keys always start with the current target triple.
#[test]
fn host_target_keys_include_the_host_triple() {
    let keys = host_target_keys();
    let host = host_triple(std::env::consts::ARCH, std::env::consts::OS);
    assert_eq!(keys.first().map(String::as_str), Some(host.as_str()));
    assert!(!keys.is_empty());
}

// Recognizes the executable formats accepted by the native installer.
#[test]
fn detects_native_executables() {
    assert!(looks_like_executable(b"\x7fELF\x02\x01\x01"));
    assert!(looks_like_executable(b"MZ\x90\x00"));
    assert!(looks_like_executable(&[0xcf, 0xfa, 0xed, 0xfe, 0, 0, 0, 0]));
    assert!(looks_like_executable(&[0xca, 0xfe, 0xba, 0xbe, 0, 0, 0, 0]));
    assert!(!looks_like_executable(b"<!DOCTYPE html>"));
    assert!(!looks_like_executable(b""));
}

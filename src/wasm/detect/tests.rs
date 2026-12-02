use super::*;

fn header(version_layer: [u8; 4]) -> Vec<u8> {
    let mut bytes = MAGIC.to_vec();
    bytes.extend_from_slice(&version_layer);
    bytes
}

// Detects core module.
#[test]
fn detects_core_module() {
    assert_eq!(
        kind_from_header(&header(CORE_VERSION)),
        Some(WasmKind::CoreModule)
    );
}

// Detects component.
#[test]
fn detects_component() {
    assert_eq!(
        kind_from_header(&header(COMPONENT_VERSION_LAYER)),
        Some(WasmKind::Component)
    );
}

// Rejects unknown version.
#[test]
fn rejects_unknown_version() {
    assert_eq!(kind_from_header(&header([0x02, 0x00, 0x00, 0x00])), None);
}

// Rejects short and non wasm input.
#[test]
fn rejects_short_and_non_wasm_input() {
    assert_eq!(kind_from_header(b"\0asm"), None);
    assert_eq!(kind_from_header(b"#!/bin/sh\n"), None);
}

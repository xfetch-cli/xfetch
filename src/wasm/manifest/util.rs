use super::model::{Limits, MANIFEST_VERSION, Manifest};

/// Fills schema gaps: unknown/missing manifest versions are treated as the
/// current schema, and zeroed limits fall back to safe defaults.
pub(crate) fn normalize(mut manifest: Manifest) -> Manifest {
    if manifest.manifest_version == 0 {
        manifest.manifest_version = MANIFEST_VERSION;
    }
    if manifest.limits.timeout_ms == 0 {
        manifest.limits.timeout_ms = Limits::default().timeout_ms;
    }
    if manifest.limits.memory_mb == 0 {
        manifest.limits.memory_mb = Limits::default().memory_mb;
    }
    if manifest.limits.output_kb == 0 {
        manifest.limits.output_kb = Limits::default().output_kb;
    }
    if manifest.limits.host_call_kb == 0 {
        manifest.limits.host_call_kb = Limits::default().host_call_kb;
    }
    if manifest.entry.trim().is_empty() {
        manifest.entry = "run".to_string();
    }
    manifest
}

/// Decodes an unsigned LEB128 value, advancing `pos`.
pub(crate) fn read_var_u32(bytes: &[u8], pos: &mut usize) -> Option<u32> {
    let mut result = 0u32;
    let mut shift = 0u32;
    loop {
        let byte = *bytes.get(*pos)?;
        *pos += 1;
        result |= u32::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Some(result);
        }
        shift += 7;
        if shift >= 35 {
            return None;
        }
    }
}

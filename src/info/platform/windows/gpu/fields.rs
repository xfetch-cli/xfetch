use std::collections::HashMap;

use crate::info::platform::shared::gpu::fields_from_name;

/// Structured fields for a stored GPU line: the CIM/`DISPLAY_DEVICE` values
/// are plain device names (`"NVIDIA GeForce GTX 1060 6GB"`).
pub fn gpu_fields(line: &str) -> HashMap<String, String> {
    fields_from_name(line)
}

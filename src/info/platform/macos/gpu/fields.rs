use std::collections::HashMap;

use crate::info::platform::shared::gpu::fields_from_name;

/// Structured fields for a stored GPU line: `system_profiler` chipset
/// models are plain device names (`"Apple M2 Pro"`).
pub fn gpu_fields(line: &str) -> HashMap<String, String> {
    fields_from_name(line)
}

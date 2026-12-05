mod signed;

use crate::cli::args::InventoryAction;
use crate::error::XFetchError;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

const SCHEMA_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Inventory {
    schema_version: u32,
    xfetch_version: String,
    os: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    distribution_id: Option<String>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    kernel_release: Option<String>,
    process_architecture: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    memory_total_bytes: Option<u64>,
}

impl Inventory {
    #[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
    fn new(
        distribution_id: Option<String>,
        kernel_release: Option<String>,
        memory_total_bytes: Option<u64>,
    ) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            xfetch_version: env!("CARGO_PKG_VERSION").to_owned(),
            os: std::env::consts::OS.to_owned(),
            distribution_id,
            kernel_release,
            process_architecture: std::env::consts::ARCH.to_owned(),
            memory_total_bytes,
        }
    }
}

const SUPPORTED_SYSTEMS: [&str; 3] = ["linux", "macos", "windows"];

pub(super) fn run(action: Option<InventoryAction>) -> Result<(), XFetchError> {
    if let Some(action) = action {
        return signed::run(action);
    }
    #[cfg(target_os = "linux")]
    {
        super::output::print_json(&linux::collect())
    }
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    {
        let (kernel_release, memory_total_bytes) =
            crate::info::system::inventory_kernel_and_memory();
        let kernel_release = kernel_release.filter(|release| valid_kernel_release(release));
        super::output::print_json(&Inventory::new(None, kernel_release, memory_total_bytes))
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        Err(XFetchError::Usage(
            "Inventory collection is supported on Linux, macOS, and Windows.".to_string(),
        ))
    }
}

pub(super) fn schema() -> Value {
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "title": "xfetch inventory report",
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "schema_version": { "const": SCHEMA_VERSION },
            "xfetch_version": { "type": "string", "minLength": 1 },
            "os": { "enum": SUPPORTED_SYSTEMS },
            "distribution_id": { "type": ["string", "null"], "pattern": "^[a-z0-9._-]+$" },
            "kernel_release": { "type": ["string", "null"], "pattern": "^[A-Za-z0-9._+-]+$" },
            "process_architecture": { "type": "string", "minLength": 1 },
            "memory_total_bytes": { "type": ["integer", "null"], "minimum": 1 }
        },
        "required": [
            "schema_version", "xfetch_version", "os", "distribution_id",
            "kernel_release", "process_architecture", "memory_total_bytes"
        ],
        "if": { "properties": { "os": { "enum": ["macos", "windows"] } } },
        "then": { "properties": { "distribution_id": { "type": "null" } } }
    })
}

fn valid_kernel_release(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._+-".contains(&byte))
}

#[cfg(target_os = "linux")]
mod linux {
    use super::{Inventory, valid_kernel_release};
    use std::fs::File;
    use std::io::{self, Read};

    const MAX_SOURCE_BYTES: u64 = 16 * 1024;

    pub(super) fn collect() -> Inventory {
        let os_release = match read_source("/etc/os-release") {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                read_source("/usr/lib/os-release")
            }
            result => result,
        };
        Inventory::new(
            os_release
                .ok()
                .as_deref()
                .and_then(distribution_id)
                .map(str::to_owned),
            read_source("/proc/sys/kernel/osrelease")
                .ok()
                .as_deref()
                .and_then(kernel_release)
                .map(str::to_owned),
            read_source("/proc/meminfo")
                .ok()
                .as_deref()
                .and_then(memory_total_bytes),
        )
    }

    fn read_source(path: &str) -> io::Result<String> {
        let mut source = String::new();
        File::open(path)?
            .take(MAX_SOURCE_BYTES + 1)
            .read_to_string(&mut source)?;
        if source.len() as u64 > MAX_SOURCE_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "inventory source is too large",
            ));
        }
        Ok(source)
    }

    fn distribution_id(source: &str) -> Option<&str> {
        let value = source
            .lines()
            .rev()
            .find_map(|line| line.strip_prefix("ID="))?;
        let value = value.trim();
        let value = value
            .strip_prefix('"')
            .and_then(|value| value.strip_suffix('"'))
            .or_else(|| {
                value
                    .strip_prefix('\'')
                    .and_then(|value| value.strip_suffix('\''))
            })
            .unwrap_or(value);
        (!value.is_empty()
            && value.bytes().all(|byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"._-".contains(&byte)
            }))
        .then_some(value)
    }

    fn kernel_release(source: &str) -> Option<&str> {
        let value = source.trim();
        valid_kernel_release(value).then_some(value)
    }

    fn memory_total_bytes(source: &str) -> Option<u64> {
        let line = source
            .lines()
            .find_map(|line| line.strip_prefix("MemTotal:"))?;
        let mut columns = line.split_ascii_whitespace();
        let kib = columns.next()?.parse::<u64>().ok()?;
        if kib == 0 || columns.next()? != "kB" || columns.next().is_some() {
            return None;
        }
        kib.checked_mul(1024)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn collects_only_the_distribution_id_from_os_release() {
            assert_eq!(
                distribution_id("NAME=\"Display Name\"\nID='test-os'\n"),
                Some("test-os")
            );
            assert_eq!(distribution_id("ID=first\nID=\"last\"\n"), Some("last"));
            assert_eq!(distribution_id("ID_LIKE=debian\n"), None);
            assert_eq!(distribution_id("ID=\"invalid value\"\n"), None);
        }

        #[test]
        fn accepts_a_kernel_release_identifier() {
            assert_eq!(kernel_release("6.12.0-1_amd64+\n"), Some("6.12.0-1_amd64+"));
            assert_eq!(kernel_release(""), None);
            assert_eq!(kernel_release("kernel\nextra"), None);
        }

        #[test]
        fn reports_memory_in_bytes_and_preserves_unavailable_values() {
            assert_eq!(
                memory_total_bytes("MemTotal: 2048 kB\nMemFree: 17 kB\n"),
                Some(2_097_152)
            );
            for input in [
                "MemFree: 17 kB",
                "MemTotal: 0 kB",
                "MemTotal: 4 MB",
                "MemTotal: 4 kB extra",
                "MemTotal: 18446744073709551615 kB",
            ] {
                assert_eq!(memory_total_bytes(input), None, "{input}");
            }
        }
    }
}

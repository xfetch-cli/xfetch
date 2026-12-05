use super::{Inventory, SCHEMA_VERSION, SUPPORTED_SYSTEMS, valid_kernel_release};
use crate::cli::{args::InventoryAction, output};
use crate::error::XFetchError;
use serde_json::{Value, json};
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};

const NAMESPACE: &str = "xfetch-inventory";
const MAX_REPORT_BYTES: u64 = 16 * 1024;

pub(super) fn run(action: InventoryAction) -> Result<(), XFetchError> {
    match action {
        InventoryAction::Sign { report, key } => {
            let (bytes, _) = load_report(&report)?;
            let mut command = ssh_keygen("sign");
            command.arg("-f").arg(key);
            let signature = execute(command, &bytes)?;
            io::stdout().lock().write_all(&signature).map_err(|error| {
                XFetchError::Fatal(format!("Cannot write inventory signature: {error}"))
            })
        }
        InventoryAction::Verify {
            report,
            signature,
            allowed_signers,
            identity,
        } => {
            let inventory = verified_report(&report, &signature, &allowed_signers, &identity)?;
            output::print_json(&json!({
                "verified": true,
                "identity": identity,
                "schema_version": inventory.schema_version,
            }))
        }
        InventoryAction::Compare {
            before,
            after,
            before_signature,
            after_signature,
            allowed_signers,
            identity,
        } => {
            let before = verified_report(&before, &before_signature, &allowed_signers, &identity)?;
            let after = verified_report(&after, &after_signature, &allowed_signers, &identity)?;
            output::print_json(&compare(&before, &after, &identity))
        }
    }
}

fn load_report(path: &Path) -> Result<(Vec<u8>, Inventory), XFetchError> {
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(MAX_REPORT_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|error| {
            XFetchError::Fatal(format!("Cannot read inventory {}: {error}", path.display()))
        })?;
    if bytes.len() as u64 > MAX_REPORT_BYTES {
        return Err(XFetchError::Usage(
            "Inventory report exceeds 16 KiB.".to_string(),
        ));
    }
    let report: Inventory = serde_json::from_slice(&bytes)
        .map_err(|error| XFetchError::Usage(format!("Invalid inventory report: {error}")))?;
    if report.schema_version != SCHEMA_VERSION
        || !SUPPORTED_SYSTEMS.contains(&report.os.as_str())
        || (report.os != "linux" && report.distribution_id.is_some())
        || report.xfetch_version.is_empty()
        || report.process_architecture.is_empty()
        || report.memory_total_bytes == Some(0)
        || report.distribution_id.as_deref().is_some_and(|value| {
            value.is_empty()
                || !value.bytes().all(|byte| {
                    byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"._-".contains(&byte)
                })
        })
        || report
            .kernel_release
            .as_deref()
            .is_some_and(|value| !valid_kernel_release(value))
    {
        return Err(XFetchError::Usage(
            "Inventory report does not match the version 1 schema.".to_string(),
        ));
    }
    Ok((bytes, report))
}

fn verified_report(
    report: &Path,
    signature: &Path,
    allowed_signers: &Path,
    identity: &str,
) -> Result<Inventory, XFetchError> {
    let (bytes, inventory) = load_report(report)?;
    let mut command = ssh_keygen("verify");
    command
        .arg("-f")
        .arg(allowed_signers)
        .arg("-I")
        .arg(identity)
        .arg("-s")
        .arg(signature);
    execute(command, &bytes)?;
    Ok(inventory)
}

fn ssh_keygen(operation: &str) -> Command {
    let mut command = Command::new("ssh-keygen");
    command.args(["-Y", operation, "-n", NAMESPACE]);
    command
}

fn execute(mut command: Command, bytes: &[u8]) -> Result<Vec<u8>, XFetchError> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| XFetchError::Fatal(format!("Cannot run OpenSSH ssh-keygen: {error}")))?;
    let mut input = child.stdin.take().expect("ssh-keygen stdin is piped");
    let (write_result, result) = std::thread::scope(|scope| {
        let writer = scope.spawn(move || input.write_all(bytes));
        let result = child.wait_with_output();
        (writer.join().expect("ssh-keygen input writer"), result)
    });
    let result =
        result.map_err(|error| XFetchError::Fatal(format!("Cannot finish ssh-keygen: {error}")))?;
    if !result.status.success() {
        let diagnostic = String::from_utf8_lossy(&result.stderr);
        return Err(XFetchError::Fatal(format!(
            "Inventory signature operation failed: {}",
            diagnostic.trim()
        )));
    }
    write_result.map_err(|error| {
        XFetchError::Fatal(format!("Cannot pass inventory to ssh-keygen: {error}"))
    })?;
    Ok(result.stdout)
}

fn compare(before: &Inventory, after: &Inventory, identity: &str) -> Value {
    let fields = [
        ("os", json!(before.os), json!(after.os)),
        (
            "xfetch_version",
            json!(before.xfetch_version),
            json!(after.xfetch_version),
        ),
        (
            "distribution_id",
            json!(before.distribution_id),
            json!(after.distribution_id),
        ),
        (
            "kernel_release",
            json!(before.kernel_release),
            json!(after.kernel_release),
        ),
        (
            "process_architecture",
            json!(before.process_architecture),
            json!(after.process_architecture),
        ),
        (
            "memory_total_bytes",
            json!(before.memory_total_bytes),
            json!(after.memory_total_bytes),
        ),
    ];
    let differences: Vec<_> = fields
        .into_iter()
        .filter_map(|(field, before, after)| {
            let status = if before.is_null() || after.is_null() {
                "unavailable"
            } else if before != after {
                "changed"
            } else {
                return None;
            };
            Some(json!({ "field": field, "status": status, "before": before, "after": after }))
        })
        .collect();
    json!({ "schema_version": 1, "identity": identity, "differences": differences })
}

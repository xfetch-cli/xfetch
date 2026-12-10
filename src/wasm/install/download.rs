use super::util::expected_sha256;
use crate::hash::verify_sha256;
use crate::wasm::detect::is_wasm_file;
use crate::wasm::manifest::Manifest;
use std::fs;
use std::io::Read;
use std::path::Path;
use std::time::Duration;

/// Upper bound for a downloaded artifact (release wasm files are small; this
/// only guards against runaway responses).
const DOWNLOAD_LIMIT: u64 = 64 * 1024 * 1024;

/// Downloads a prebuilt artifact from `url` and installs it, optionally with
/// the manifest shipped by the source repository.
///
/// `sha256` is the `--sha256` CLI value and takes precedence over the manifest
/// `sha256` field. When neither supplies a digest the artifact is installed as
/// before, after printing an explicit unverified-integrity warning.
pub fn download_and_install(
    url: &str,
    mut manifest: Option<Manifest>,
    sha256: Option<&str>,
    dest_dir: &Path,
    prefix: &str,
    name: &str,
    label: &str,
) -> Result<(), String> {
    let expected = expected_sha256(sha256, manifest.as_ref())?;

    // Record the enforced digest in the installed sidecar so the provenance
    // survives the install even when the source manifest lacked it.
    if let (Some(manifest), Some(hash)) = (manifest.as_mut(), expected.as_ref()) {
        manifest.sha256 = Some(hash.clone());
    }

    let Some(expected) = expected else {
        return Err(format!(
            "refusing to install wasm {} '{}' from '{}': no SHA-256 checksum was supplied",
            label, name, url
        ));
    };

    crate::runtime::info(format!(
        "Downloading wasm {} '{}' from {}...",
        label, name, url
    ));

    let mut response = ureq::get(url)
        .config()
        .timeout_global(Some(Duration::from_secs(120)))
        .build()
        .call()
        .map_err(|err| format!("Failed to download '{}': {}", url, err))?;

    let mut bytes = Vec::new();
    response
        .body_mut()
        .with_config()
        .limit(DOWNLOAD_LIMIT + 1)
        .reader()
        .take(DOWNLOAD_LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|err| format!("Failed to read '{}': {}", url, err))?;

    if bytes.len() as u64 > DOWNLOAD_LIMIT {
        return Err(format!(
            "Downloaded artifact exceeds the {} MiB limit",
            DOWNLOAD_LIMIT / (1024 * 1024)
        ));
    }

    verify_sha256(&bytes, &expected).map_err(|err| {
        format!(
            "Refusing to install wasm {} '{}' from '{}': {}",
            label, name, url, err
        )
    })?;
    crate::runtime::info(format!("Verified SHA-256 {}", expected));

    fs::create_dir_all(dest_dir)
        .map_err(|err| format!("Failed to create {} directory: {}", label, err))?;

    let wasm_dest = dest_dir.join(format!("{}{}.wasm", prefix, name));
    crate::atomic_fs::write_atomic(&wasm_dest, &bytes)
        .map_err(|err| format!("Failed to write '{}': {}", wasm_dest.display(), err))?;

    if !is_wasm_file(&wasm_dest) {
        let _ = fs::remove_file(&wasm_dest);
        return Err(format!(
            "Downloaded file from '{}' is not a WebAssembly binary",
            url
        ));
    }

    if let Some(manifest) = manifest {
        let sidecar = dest_dir.join(format!("{}{}.json", prefix, name));
        crate::atomic_fs::write_atomic(
            &sidecar,
            &serde_json::to_vec_pretty(&manifest)
                .map_err(|err| format!("Failed to serialize manifest: {}", err))?,
        )
        .map_err(|err| format!("Failed to write manifest '{}': {}", sidecar.display(), err))?;
    }

    crate::runtime::info(format!(
        "Installed wasm {} '{}' to {}",
        label,
        name,
        wasm_dest.display()
    ));
    Ok(())
}

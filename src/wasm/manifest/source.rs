use super::model::{LoadedManifest, MANIFEST_SECTION, Manifest, ManifestSource};
use super::util::{normalize, read_var_u32};
use std::fs;
use std::path::{Path, PathBuf};

/// Loads the manifest for `artifact`, trying the sidecar then the embedded
/// custom section.
///
/// A malformed sidecar is reported as an error; a missing manifest yields the
/// restrictive default.
pub fn load(artifact: &Path) -> Result<LoadedManifest, String> {
    if let Some(sidecar) = sidecar_path(artifact)
        && sidecar.is_file()
    {
        let bytes = fs::read(&sidecar)
            .map_err(|err| format!("Failed to read manifest '{}': {}", sidecar.display(), err))?;
        let manifest: Manifest = serde_json::from_slice(&bytes).map_err(|err| {
            format!(
                "Invalid manifest '{}': {} (see docs/WASM.md)",
                sidecar.display(),
                err
            )
        })?;
        return Ok(LoadedManifest {
            manifest: normalize(manifest),
            source: ManifestSource::Sidecar(sidecar),
        });
    }

    if let Ok(bytes) = fs::read(artifact)
        && let Some(section) = read_custom_section(&bytes, MANIFEST_SECTION)
        && let Ok(manifest) = serde_json::from_slice::<Manifest>(section)
    {
        return Ok(LoadedManifest {
            manifest: normalize(manifest),
            source: ManifestSource::Embedded,
        });
    }

    Ok(LoadedManifest {
        manifest: Manifest::default(),
        source: ManifestSource::Default,
    })
}

/// The sidecar path for an artifact: `name.wasm` -> `name.json`.
pub fn sidecar_path(artifact: &Path) -> Option<PathBuf> {
    let stem = artifact.file_stem()?;
    Some(artifact.with_file_name(format!("{}.json", stem.to_string_lossy())))
}

/// Human-readable guest name: manifest `name` or the artifact stem.
pub fn display_name(artifact: &Path) -> String {
    artifact
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| artifact.display().to_string())
}

/// Reads a custom section payload from a core module or component binary.
///
/// The section framing is the same for both shapes: section id (0 = custom),
/// LEB128 size, then for custom sections a LEB128-length name. The parser is
/// defensive: any truncation or malformed length returns `None`.
pub fn read_custom_section<'a>(bytes: &'a [u8], name: &str) -> Option<&'a [u8]> {
    if bytes.len() < 8 || bytes[..4] != *b"\0asm" {
        return None;
    }

    let mut pos = 8usize;
    while pos < bytes.len() {
        let id = *bytes.get(pos)?;
        pos += 1;
        let size = read_var_u32(bytes, &mut pos)? as usize;
        let end = pos.checked_add(size)?;
        if end > bytes.len() {
            return None;
        }
        if id == 0 {
            let mut name_pos = pos;
            let name_len = read_var_u32(bytes, &mut name_pos)? as usize;
            let name_end = name_pos.checked_add(name_len)?;
            if name_end <= end && bytes.get(name_pos..name_end) == Some(name.as_bytes()) {
                return Some(&bytes[name_end..end]);
            }
        }
        pos = end;
    }

    None
}

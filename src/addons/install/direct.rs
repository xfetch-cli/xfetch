use crate::addons::model::AddonKind;
use std::path::Path;

use super::infer::{infer_name, is_url};
use super::manifest::{parse_manifest, write_sidecar};

/// Installs a direct guest artifact file or URL. This is the path used when
/// the user passes `--name` or `--manifest`, which the directory/repository
/// installers do not support.
pub fn install_direct(
    kind: AddonKind,
    source: &str,
    sha256: Option<&str>,
    name_override: Option<&str>,
    manifest_path: Option<&str>,
) -> Result<String, String> {
    let name = infer_name(kind, source, name_override)?;
    let directory = kind.directory();
    let manifest = manifest_path.map(parse_manifest).transpose()?;

    if is_url(source) {
        crate::addons::runtime::download_install(
            source,
            manifest,
            sha256,
            &directory,
            kind.prefix(),
            &name,
            kind.label(),
        )?;
        kind.remove_native_artifact(&name);
        return Ok(name);
    }

    let path = Path::new(source);
    if !path.is_file() || !crate::addons::runtime::is_guest_artifact(path) {
        return Err(format!(
            "'{}' is not a guest artifact accepted by an installed runtime layer; \
             install one with 'xfetch install wasm' or use a native addon source directory",
            source
        ));
    }

    crate::addons::runtime::install_file(
        path,
        sha256,
        &directory,
        kind.prefix(),
        &name,
        kind.label(),
    )?;
    kind.remove_native_artifact(&name);

    if let Some(manifest) = manifest {
        write_sidecar(kind, &name, &manifest, manifest_path)?;
    }

    Ok(name)
}

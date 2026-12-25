use crate::addons::catalog::CatalogEntry;
use crate::addons::model::AddonKind;
use crate::addons::receipt::InstallReceipt;

use super::source::UpdateSource;

pub(super) fn resolve_source(
    _kind: AddonKind,
    name: &str,
    receipt: Option<&InstallReceipt>,
    entry: Option<&CatalogEntry>,
) -> Result<UpdateSource, String> {
    if let Some(receipt) = receipt {
        match receipt.source.as_str() {
            "local" => {
                let path = receipt
                    .path
                    .clone()
                    .ok_or_else(|| "receipt has no local path".to_string())?;
                return Ok(UpdateSource::Local(path));
            }
            "url" => {
                let url = receipt
                    .path
                    .clone()
                    .ok_or_else(|| "receipt has no URL".to_string())?;
                return Ok(UpdateSource::Url(url));
            }
            "repo" => {
                return Ok(UpdateSource::Repo {
                    name: receipt.path.clone().unwrap_or_else(|| name.to_string()),
                    repo: receipt.repo.clone(),
                    reference: receipt.reference.clone(),
                });
            }
            _ => {}
        }
    }

    if let Some(entry) = entry {
        return Ok(UpdateSource::Catalog(Box::new(entry.clone())));
    }

    Ok(UpdateSource::Repo {
        name: name.to_string(),
        repo: receipt.and_then(|receipt| receipt.repo.clone()),
        reference: receipt.and_then(|receipt| receipt.reference.clone()),
    })
}

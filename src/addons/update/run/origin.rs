use crate::addons::catalog::CatalogEntry;
use crate::addons::receipt::InstallReceipt;

pub(super) struct ReceiptOrigin {
    pub(super) source: &'static str,
    pub(super) repo: Option<String>,
    pub(super) path: Option<String>,
    pub(super) reference: Option<String>,
}

pub(super) fn prebuilt_origin(
    previous: Option<&InstallReceipt>,
    entry: &CatalogEntry,
) -> ReceiptOrigin {
    match previous {
        Some(previous) if previous.source == "repo" => ReceiptOrigin {
            source: "repo",
            repo: previous.repo.clone().or_else(|| entry.repo.clone()),
            path: previous.path.clone(),
            reference: previous.reference.clone(),
        },
        Some(previous) if previous.source == "catalog" => ReceiptOrigin {
            source: "catalog",
            repo: previous.repo.clone().or_else(|| entry.repo.clone()),
            path: previous.path.clone().or_else(|| entry.path.clone()),
            reference: previous
                .reference
                .clone()
                .or_else(|| entry.reference.clone()),
        },
        _ => ReceiptOrigin {
            source: "catalog",
            repo: entry.repo.clone(),
            path: entry.path.clone(),
            reference: entry.reference.clone(),
        },
    }
}

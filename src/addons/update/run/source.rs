use crate::addons::catalog::CatalogEntry;
use crate::addons::model::AddonKind;
use crate::addons::receipt::InstallMethod;

use super::super::install_all::install_one;

/// Where the next version should be built from.
pub(super) enum UpdateSource {
    Catalog(Box<CatalogEntry>),
    Local(String),
    Url(String),
    Repo {
        name: String,
        repo: Option<String>,
        reference: Option<String>,
    },
}

impl UpdateSource {
    pub(super) fn install(&self, kind: AddonKind, name: &str) -> Result<(), String> {
        match self {
            Self::Catalog(entry) => install_one(
                kind,
                entry.install_name(),
                entry.repo.as_deref(),
                None,
                entry.reference.as_deref(),
            ),
            Self::Local(path) => install_one(kind, path, None, None, None),
            Self::Url(url) => install_one(kind, url, None, None, None),
            Self::Repo {
                name: source_name,
                repo,
                reference,
            } => install_one(
                kind,
                source_name,
                repo.as_deref(),
                None,
                reference.as_deref(),
            )
            .or_else(|_| {
                // Some receipts store the installed name separately from the
                // package name; retry with the requested name.
                install_one(kind, name, repo.as_deref(), None, reference.as_deref())
            }),
        }
    }

    pub(super) fn label(&self) -> &'static str {
        match self {
            Self::Catalog(_) => "catalog",
            Self::Local(_) => "local",
            Self::Url(_) => "url",
            Self::Repo { .. } => "repo",
        }
    }

    pub(super) fn repo(&self) -> Option<&str> {
        match self {
            Self::Catalog(entry) => entry.repo.as_deref(),
            Self::Repo { repo, .. } => repo.as_deref(),
            Self::Local(_) | Self::Url(_) => None,
        }
    }

    pub(super) fn path(&self) -> Option<&str> {
        match self {
            Self::Catalog(entry) => entry.path.as_deref(),
            Self::Local(path) | Self::Url(path) => Some(path),
            Self::Repo { name, .. } => Some(name),
        }
    }

    pub(super) fn reference(&self) -> Option<&str> {
        match self {
            Self::Catalog(entry) => entry.reference.as_deref(),
            Self::Repo { reference, .. } => reference.as_deref(),
            Self::Local(_) | Self::Url(_) => None,
        }
    }

    pub(super) fn method(&self) -> InstallMethod {
        match self {
            Self::Url(_) => InstallMethod::Prebuilt,
            Self::Local(path) if std::path::Path::new(path).is_file() => InstallMethod::Prebuilt,
            Self::Catalog(_) | Self::Repo { .. } | Self::Local(_) => InstallMethod::Source,
        }
    }
}

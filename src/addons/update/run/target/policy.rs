use crate::addons::receipt::{InstallMethod, InstallReceipt};

use super::super::options::UpdateOptions;

pub(super) struct InstallPolicy {
    pub(super) allow_prebuilt: bool,
    pub(super) strict_prebuilt: bool,
}

/// Follow the recorded install method by default. --source and
/// --prebuilt override it explicitly. Local and URL installs keep
/// tracking their original source. Prebuilt failures stay fail-closed:
/// a digest, metadata or receipt error never turns into a source build.
pub(super) fn install_policy(
    receipt: Option<&InstallReceipt>,
    options: &UpdateOptions,
) -> InstallPolicy {
    let receipt_method = receipt.and_then(|receipt| receipt.method);
    let keep_source = matches!(
        receipt.map(|receipt| receipt.source.as_str()),
        Some("local" | "url")
    );
    let prefer_prebuilt = if options.source {
        false
    } else if options.prebuilt {
        true
    } else {
        !matches!(receipt_method, Some(InstallMethod::Source))
    };
    let strict_prebuilt =
        options.prebuilt || matches!(receipt_method, Some(InstallMethod::Prebuilt));
    let allow_prebuilt = prefer_prebuilt && (!keep_source || options.prebuilt);
    InstallPolicy {
        allow_prebuilt,
        strict_prebuilt,
    }
}

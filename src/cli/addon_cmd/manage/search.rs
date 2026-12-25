use crate::addons::catalog;
use crate::addons::model::AddonKind;
use crate::error::XFetchError;

pub(crate) fn search(kind: AddonKind, query: Option<&str>, json: bool) -> Result<(), XFetchError> {
    catalog::print_search(kind, query, json).map_err(XFetchError::Network)
}

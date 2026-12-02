mod addons;
mod cache;
mod environment;
mod network;
mod terminal;

pub(crate) use addons::check_addons;
pub(crate) use cache::check_cache;
pub(crate) use environment::{check_configuration, check_environment};
pub(crate) use network::check_network;
pub(crate) use terminal::check_terminal;

#[cfg(test)]
pub(crate) use terminal::image_protocol;

use crate::cli::doctor::report::{Check, Status};

pub(crate) fn push(
    checks: &mut Vec<Check>,
    category: &str,
    name: &str,
    status: Status,
    detail: impl Into<String>,
) {
    checks.push(Check {
        category: category.to_string(),
        name: name.to_string(),
        status,
        detail: detail.into(),
    });
}

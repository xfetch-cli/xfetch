use crate::addons::model::{AddonEntry, AddonKind};
use crate::addons::{self};
use crate::cli::output::print_addon_list_json;
use crate::config::Config;
use crate::effects::list_effects;
use crate::error::XFetchError;
use crate::extensions::list_extensions;
use crate::plugins::list_plugins;

pub(crate) fn list(
    kind: AddonKind,
    verbose: bool,
    json: bool,
    config: &dyn Fn() -> Config,
) -> Result<(), XFetchError> {
    let installed = list_installed(kind)?;
    let config = config();
    let entries = installed
        .into_iter()
        .map(|(name, path)| AddonEntry::load(kind, &name, &path, &config))
        .collect::<Vec<_>>();
    if json {
        print_addon_list_json(kind, &entries)
    } else {
        addons::report::print_list(kind, &entries, verbose);
        Ok(())
    }
}

fn list_installed(kind: AddonKind) -> Result<Vec<(String, std::path::PathBuf)>, XFetchError> {
    match kind {
        AddonKind::Plugin => list_plugins(),
        AddonKind::Effect => list_effects(),
        AddonKind::Extension => list_extensions(),
        AddonKind::Command => crate::commands::list_commands(),
        AddonKind::Layer => crate::layers::list_layers(),
    }
    .map_err(XFetchError::Addon)
}

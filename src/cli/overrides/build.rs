use crate::cli::args::Cli;
use crate::config::{ConfigOverrides, ModuleConfig};
use crate::runtime;

pub fn build(cli: &Cli) -> ConfigOverrides {
    let modules = cli.modules.as_ref().and_then(|list| {
        let parsed: Vec<ModuleConfig> = list
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(|item| ModuleConfig::Simple(item.to_string()))
            .collect();
        (!parsed.is_empty()).then_some(parsed)
    });

    ConfigOverrides {
        theme: cli.theme.clone(),
        layout: cli.layout.clone(),
        modules,
        no_color: runtime::no_color(),
        offline: cli.offline,
        no_cache: cli.no_cache,
    }
}

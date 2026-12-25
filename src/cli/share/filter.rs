use crate::config::ModuleConfig;

/// Core modules hidden by `--share` regardless of configuration.
const DEFAULT_HIDDEN: &[&str] = &[
    "user",
    "hostname",
    "host",
    "header",
    "local_ip",
    "local_ip:v6",
    "public_ip",
    "interfaces",
    "neighbors",
    "dns",
    "wifi",
    "palette",
    "plugin",
];

pub(super) fn visible_modules(modules: &[ModuleConfig], hide: &[String]) -> Vec<ModuleConfig> {
    let mut visible = Vec::new();

    for module in modules {
        match module {
            ModuleConfig::Simple(key) if !is_hidden(key, hide) => visible.push(module.clone()),
            ModuleConfig::Simple(_) => {}
            ModuleConfig::Group { modules, .. } => {
                visible.extend(visible_modules(modules, hide));
            }
        }
    }

    visible
}

pub(crate) fn is_hidden(key: &str, hide: &[String]) -> bool {
    DEFAULT_HIDDEN
        .iter()
        .copied()
        .chain(hide.iter().map(String::as_str))
        .any(|hidden| matches_hidden(key, hidden))
}

pub(crate) fn matches_hidden(key: &str, hidden: &str) -> bool {
    key == hidden
        || key
            .strip_prefix(hidden)
            .is_some_and(|rest| rest.starts_with(':'))
        || hidden.strip_suffix(":*").is_some_and(|prefix| {
            key.strip_prefix(prefix)
                .is_some_and(|rest| rest.starts_with(':'))
        })
}

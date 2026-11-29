use crate::cli::Cli;
use crate::config::{Config, ModuleConfig, load_config_file};
use crate::error::XFetchError;
use crate::info::Info;
use crate::ui;
use crate::ui::nodes::RenderNode;
use serde::Serialize;
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::io::{self, Write};

const SCHEMA_VERSION: u32 = 1;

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
    "palette",
    "plugin",
];

#[derive(Serialize)]
struct ShareJson {
    schema_version: u32,
    values: BTreeMap<String, String>,
}

pub(crate) fn args_allowed() -> bool {
    allowed_args(std::env::args_os().skip(1))
}

pub(crate) fn run(cli: &Cli) -> Result<(), XFetchError> {
    match render(cli) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(error) => Err(XFetchError::Fatal(error.to_string())),
    }
}

fn render(cli: &Cli) -> io::Result<()> {
    let config = share_config(load_config_file(cli.config.clone()));
    let (info, _) = Info::with_config(&config, false);
    let nodes = crate::ui::nodes::prepare_render_tree(&info, &config.modules, &config);

    let mut output = io::stdout().lock();
    if cli.json {
        let report = ShareJson {
            schema_version: SCHEMA_VERSION,
            values: plain_values(&nodes),
        };
        let text = serde_json::to_string_pretty(&report).map_err(io::Error::other)?;
        return writeln!(output, "{text}");
    }

    for line in ui::render_plain(&nodes, &config) {
        writeln!(output, "{}", console::strip_ansi_codes(&line))?;
    }
    Ok(())
}

fn share_config(mut config: Config) -> Config {
    let hidden = config.share_hide.clone();
    config.modules = visible_modules(&config.modules, &hidden);
    config.layout = Some("minimal".to_string());
    config.no_color = true;
    config.show_colors = false;
    config.disable_ip_fetching = Some(true);
    config.info_plugins.clear();
    config.effects = None;
    config.logo_animation = None;
    config.daemon = false;
    config.daemon_live = false;
    config
}

fn visible_modules(modules: &[ModuleConfig], hide: &[String]) -> Vec<ModuleConfig> {
    modules
        .iter()
        .filter_map(|module| match module {
            ModuleConfig::Simple(key) if !is_hidden(key, hide) => Some(module.clone()),
            ModuleConfig::Simple(_) => None,
            ModuleConfig::Group { title, modules } => {
                let children = visible_modules(modules, hide);
                (!children.is_empty()).then(|| ModuleConfig::Group {
                    title: title.clone(),
                    modules: children,
                })
            }
        })
        .collect()
}

fn is_hidden(key: &str, hide: &[String]) -> bool {
    DEFAULT_HIDDEN
        .iter()
        .copied()
        .chain(hide.iter().map(String::as_str))
        .any(|hidden| matches_hidden(key, hidden))
}

fn matches_hidden(key: &str, hidden: &str) -> bool {
    key == hidden
        || key
            .strip_prefix(hidden)
            .is_some_and(|rest| rest.starts_with(':'))
        || hidden.strip_suffix(":*").is_some_and(|prefix| {
            key.strip_prefix(prefix)
                .is_some_and(|rest| rest.starts_with(':'))
        })
}

fn plain_values(nodes: &[RenderNode]) -> BTreeMap<String, String> {
    let mut values = BTreeMap::new();
    collect_values(nodes, &mut values);
    values
}

fn collect_values(nodes: &[RenderNode], values: &mut BTreeMap<String, String>) {
    for node in nodes {
        match node {
            RenderNode::Line { key, value, .. } => {
                values.insert(key.clone(), console::strip_ansi_codes(value).to_string());
            }
            RenderNode::Group { children, .. } => collect_values(children, values),
        }
    }
}

fn allowed_args<I, S>(args: I) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let mut expect_config = false;
    for arg in args {
        if expect_config {
            expect_config = false;
            continue;
        }
        match arg.as_ref().to_str() {
            Some("--share" | "--json") => {}
            Some("-c" | "--config") => expect_config = true,
            Some(value)
                if value.starts_with("--config=")
                    || (value.starts_with("-c") && value.len() > 2 && !value.starts_with("--")) => {
            }
            _ => return false,
        }
    }
    !expect_config
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensitive_core_modules_are_hidden_by_default() {
        for key in [
            "user",
            "hostname",
            "host",
            "header",
            "local_ip",
            "local_ip:v6",
            "public_ip",
            "interfaces",
            "palette",
            "plugin:weather",
        ] {
            assert!(is_hidden(key, &[]), "{key} should be hidden");
        }
    }

    #[test]
    fn regular_modules_are_visible_by_default() {
        for key in [
            "os",
            "kernel",
            "cpu",
            "memory",
            "disk",
            "packages",
            "packages:pacman",
            "shell",
            "terminal",
        ] {
            assert!(!is_hidden(key, &[]), "{key} should be visible");
        }
    }

    #[test]
    fn share_hide_accepts_exact_and_prefix_keys() {
        let hide = vec![
            "disk".to_string(),
            "packages".to_string(),
            "plugin:weather".to_string(),
            "custom:*".to_string(),
        ];
        assert!(is_hidden("disk", &hide));
        assert!(is_hidden("packages", &hide));
        assert!(is_hidden("packages:pacman", &hide));
        assert!(is_hidden("plugin:weather", &hide));
        assert!(is_hidden("custom:thing", &hide));
        assert!(!is_hidden("cpu", &hide));
    }

    #[test]
    fn groups_are_dropped_when_all_children_are_hidden() {
        let modules = vec![
            ModuleConfig::Simple("os".to_string()),
            ModuleConfig::Group {
                title: "Private".to_string(),
                modules: vec![
                    ModuleConfig::Simple("user".to_string()),
                    ModuleConfig::Simple("hostname".to_string()),
                ],
            },
        ];
        let visible = visible_modules(&modules, &[]);
        assert_eq!(visible.len(), 1);
        assert!(matches!(&visible[0], ModuleConfig::Simple(key) if key.as_str() == "os"));
    }

    #[test]
    fn share_config_disables_addons_and_public_ip() {
        let config = Config {
            disable_ip_fetching: Some(false),
            info_plugins: vec![crate::config::InfoPluginConfig {
                plugin: "weather".to_string(),
                args: None,
                timeout_secs: None,
            }],
            effects: Some(crate::config::EffectConfigList::Single(
                crate::config::EffectConfig::default(),
            )),
            logo_animation: Some(crate::config::LogoAnimationConfig::default()),
            ..Config::default()
        };

        let shared = share_config(config);

        assert_eq!(shared.disable_ip_fetching, Some(true));
        assert!(shared.info_plugins.is_empty());
        assert!(shared.effects.is_none());
        assert!(shared.logo_animation.is_none());
        assert_eq!(shared.layout.as_deref(), Some("minimal"));
        assert!(shared.no_color);
    }

    #[test]
    fn share_arguments_allow_only_the_supported_flags() {
        assert!(allowed_args(["--share"]));
        assert!(allowed_args(["--share", "--json"]));
        assert!(allowed_args(["--config", "config.jsonc", "--share"]));
        assert!(allowed_args(["--share", "--config=config.jsonc"]));
        assert!(allowed_args(["--share", "-c", "config.jsonc"]));
        assert!(allowed_args(["--share", "-cconfig.jsonc"]));
        assert!(!allowed_args(["--share", "--get", "hostname"]));
        assert!(!allowed_args(["--share", "--layout", "minimal"]));
        assert!(!allowed_args(["--share", "--config"]));
    }
}

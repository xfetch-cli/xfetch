use crate::config::{Config, EffectConfigList, ModuleConfig};

use super::super::kind::AddonKind;

pub(crate) fn is_enabled(kind: AddonKind, name: &str, config: &Config) -> bool {
    match kind {
        AddonKind::Plugin => {
            let info_configured = config
                .info_plugins
                .iter()
                .any(|plugin| plugin.plugin == name);
            let info_rendered = modules_include_plugin(&config.modules, name);
            let logo_configured = config
                .logo_animation
                .as_ref()
                .and_then(|animation| animation.plugin.as_deref())
                == Some(name);
            (info_configured && info_rendered) || logo_configured
        }
        AddonKind::Effect => match &config.effects {
            Some(EffectConfigList::Single(effect)) => effect.plugin.as_deref() == Some(name),
            Some(EffectConfigList::Multiple(effects)) => effects
                .iter()
                .any(|effect| effect.plugin.as_deref() == Some(name)),
            None => false,
        },
        AddonKind::Extension => config
            .config_providers
            .iter()
            .any(|provider| provider.extension == name),
        AddonKind::Command => true,
        AddonKind::Layer => true,
    }
}

fn modules_include_plugin(modules: &[ModuleConfig], name: &str) -> bool {
    let key = format!("plugin:{name}");
    modules.iter().any(|module| match module {
        ModuleConfig::Simple(value) => value == &key,
        ModuleConfig::Group { modules, .. } => modules_include_plugin(modules, name),
    })
}

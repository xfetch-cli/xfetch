use crate::config::Config;

pub(crate) fn apply_execution_policy(config: &mut Config, run_addons: bool) {
    config.effects = None;
    if let Some(animation) = config.logo_animation.as_mut() {
        animation.plugin = None;
        if animation.frames_path.is_none() {
            config.logo_animation = None;
        }
    }
    config.daemon = false;
    config.daemon_live = false;
    config.config_providers.clear();
    config.layers.clear();
    if !run_addons {
        config.info_plugins.clear();
    }
}

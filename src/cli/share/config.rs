use crate::config::Config;

use super::filter::visible_modules;

pub(super) fn share_config(mut config: Config) -> Config {
    let hidden = config.share_hide.clone();
    config.modules = visible_modules(&config.modules, &hidden);
    config.layout = Some("minimal".to_string());
    config.no_color = true;
    config.show_colors = false;
    config.disable_ip_fetching = Some(true);
    config.info_plugins.clear();
    config.layers.clear();
    config.effects = None;
    config.logo_animation = None;
    config.daemon = false;
    config.daemon_live = false;
    config
}

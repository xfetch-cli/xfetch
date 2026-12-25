use super::super::logo::{self, ConfiguredLogo};
use super::super::modules;
use super::signature::logo_signature;
use crate::config::Config;
use crate::info::Info;
use std::collections::HashSet;

pub(crate) struct PreviewCache {
    pub(super) info: Option<Info>,
    probed_modules: HashSet<String>,
    probe_signature: String,
    logo: Option<ConfiguredLogo>,
    logo_signature: String,
    pub(super) image_cache: Option<(String, Vec<String>)>,
    force_no_cache: bool,
}

impl PreviewCache {
    pub(crate) fn new() -> Self {
        Self {
            info: None,
            probed_modules: HashSet::new(),
            probe_signature: String::new(),
            logo: None,
            logo_signature: String::new(),
            image_cache: None,
            force_no_cache: false,
        }
    }

    pub(crate) fn refresh(&mut self) {
        self.invalidate_info(true);
    }

    pub(crate) fn invalidate_info(&mut self, force_no_cache: bool) {
        self.info = None;
        self.probed_modules.clear();
        self.probe_signature.clear();
        if force_no_cache {
            self.force_no_cache = true;
        }
    }

    pub(super) fn ensure_info(&mut self, config: &Config) {
        let needed: HashSet<String> = modules::flatten(&config.modules).into_iter().collect();
        let signature = format!(
            "{:?}|{:?}|{:?}|{:?}",
            config.info_plugins,
            config.disable_cache,
            config.disable_ip_fetching,
            config.os_wsl_style
        );
        if self.info.is_some()
            && needed.is_subset(&self.probed_modules)
            && signature == self.probe_signature
        {
            return;
        }
        let no_cache = if self.force_no_cache {
            self.force_no_cache = false;
            let mut clone = config.clone();
            clone.disable_cache = Some(true);
            Some(clone)
        } else {
            None
        };
        let config = no_cache.as_ref().unwrap_or(config);
        let (info, _) = Info::with_config(config, false);
        self.info = Some(info);
        self.probed_modules = needed;
        self.probe_signature = signature;
    }

    pub(super) fn logo(&mut self, config: &Config) -> Option<&ConfiguredLogo> {
        let signature = logo_signature(config);
        if signature != self.logo_signature {
            self.logo = logo::load(config);
            self.logo_signature = signature;
        }
        self.logo.as_ref()
    }
}

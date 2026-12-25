use super::*;
use crate::config::{Config, ModuleConfig};

fn config(modules: Vec<ModuleConfig>) -> Config {
    Config {
        modules,
        ..Config::default()
    }
}

fn simple(keys: &[&str]) -> Vec<ModuleConfig> {
    keys.iter()
        .map(|key| ModuleConfig::Simple((*key).to_string()))
        .collect()
}

mod groups;
mod plugins;
mod preview;
mod reorder;
mod rows;

#![recursion_limit = "256"]

mod addons;
mod atomic_fs;
mod cache;
mod cli;
mod commands;
mod config;
mod effects;
mod error;
mod extensions;
mod hash;
mod info;
mod install_support;
mod layers;
mod logos;
mod net;
mod plugins;
mod runtime;
mod subprocess;
mod themes;
mod ui;
#[cfg(feature = "update")]
mod update;
mod wasm;

fn main() {
    let Some(cli) = cli::parse_args() else {
        return;
    };
    error::exit_on_error(cli::run(cli));
}

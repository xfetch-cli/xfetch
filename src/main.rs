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
mod logos;
mod plugins;
mod runtime;
mod subprocess;
mod themes;
mod ui;
#[cfg(feature = "update")]
mod update;
mod wasm;

use clap::Parser;

fn main() {
    let cli = cli::Cli::parse();
    if cli.share {
        if std::env::args_os()
            .skip(1)
            .any(|arg| !matches!(arg.to_str(), Some("--share" | "--json")))
        {
            eprintln!("Use xfetch --share or xfetch --share --json without other arguments.");
            std::process::exit(2);
        }
        if let Err(error) = share::print(cli.json) {
            if error.kind() != std::io::ErrorKind::BrokenPipe {
                eprintln!("xfetch: {error}");
                std::process::exit(1);
            }
        }
        return;
    }
    error::exit_on_error(cli::run(cli));
}

mod share;

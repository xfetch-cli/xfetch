use clap::Subcommand;

use crate::cli::args::addons::AddonCommands;

#[derive(Subcommand, Debug)]
pub enum AddonFamilyCommands {
    /// Manage plugins.
    #[command(alias = "plugins")]
    Plugin {
        #[command(subcommand)]
        action: AddonCommands,
    },
    /// Manage config-provider extensions.
    #[command(alias = "extensions")]
    Extension {
        #[command(subcommand)]
        action: AddonCommands,
    },
    /// Manage CLI command addons.
    #[command(alias = "commands")]
    Command {
        #[command(subcommand)]
        action: AddonCommands,
    },
    /// Manage layers: top-level commands and fetch hooks.
    #[command(
        alias = "layers",
        alias = "capas",
        after_help = "Layer install examples:\n  xfetch layer install git-context\n  xfetch layer install ./layers/git-context\n  xfetch layer install https://example.com/xfetch-layer-demo.wasm --sha256 <64-hex-digest>\n\nA bare layer name is resolved through the ordered xfetch-layers routing catalog (dev first). Use --repo to bypass routing.\n\nEach installed layer owns its own --help: xfetch <layer> --help."
    )]
    Layer {
        #[command(subcommand)]
        action: AddonCommands,
    },
    /// Run an installed command addon.
    Run {
        /// Installed command name.
        name: String,
        /// Render the output through the core layout and logo.
        #[arg(long)]
        render: bool,
        /// Arguments passed to the command.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
}

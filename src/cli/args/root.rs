use clap::{Parser, Subcommand, ValueEnum};

use super::addons::{AddonCommands, AddonKindArg};
use super::config::ConfigCommands;
use super::misc::{LogoCommands, SchemaKind, ThemeCommands, WasmCommands};

#[derive(Parser, Debug)]
#[command(
    name = "xfetch",
    author,
    version,
    about,
    long_about = None,
    after_help = "Examples:\n  xfetch\n  xfetch --json\n  xfetch --share\n  xfetch --share --json\n  xfetch --tui\n  xfetch --get os,cpu,memory\n  xfetch --modules os,kernel,cpu --layout compact\n  xfetch --config ~/.config/xfetch/config.jsonc\n  xfetch --gen-config\n  xfetch --gen-config --layout tree\n  xfetch --list-layouts\n  xfetch --list-modules\n  xfetch --clean-cache\n  xfetch --daemon\n  xfetch --daemon-stop\n  xfetch doctor\n  xfetch doctor --json --network\n  xfetch modules --json\n  xfetch config validate\n  xfetch config print\n  xfetch config get layout\n  xfetch config set layout right\n  xfetch completions zsh\n  xfetch man\n  xfetch addon plugin install animate-logo\n  xfetch plugin install animate-logo\n  xfetch plugin install --all\n  xfetch plugin update --all --check\n  xfetch plugin rollback animate-logo\n  xfetch plugin list --verbose\n  xfetch plugin info animate-logo\n  xfetch plugin search logo\n  xfetch plugin remove animate-logo\n  xfetch effects install decrypt\n  xfetch extension install config-roulette\n  xfetch layer install demo\n  xfetch demo -- hello\n  xfetch wasm inspect ./plugin.wasm\n  xfetch wasm run ./plugin.wasm --request '{\"version\":1,\"kind\":\"info_provider\"}'\n  xfetch wasm wit\n  xfetch theme list\n  xfetch theme set dracula\n  xfetch theme remove dracula\n  xfetch theme export my-theme\n  xfetch update --check\n  xfetch update"
)]
pub struct Cli {
    /// Print a plain report for sharing, hiding sensitive modules.
    #[arg(long)]
    pub share: bool,

    /// Open the interactive configuration preview.
    #[arg(long)]
    pub tui: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,

    /// Path to the configuration file to use.
    #[arg(short, long, global = true)]
    pub config: Option<String>,

    /// Generate a starter config file and exit.
    #[arg(long, global = true)]
    pub gen_config: bool,

    /// Logo to embed in the generated config, overriding the detected
    /// OS/distro (e.g. `--logo arch`, `--logo windows-11`). Only used with
    /// `--gen-config`; requires network access to the logos catalog.
    #[arg(long, global = true)]
    pub logo: Option<String>,

    /// Layout name. Overrides the configured layout at runtime; with
    /// `--gen-config` it selects the generated layout instead.
    #[arg(long, global = true)]
    pub layout: Option<String>,

    /// Theme name. Overrides the configured theme at runtime.
    #[arg(long, global = true)]
    pub theme: Option<String>,

    /// Print the layout names accepted by `--layout` and exit.
    #[arg(long, global = true)]
    pub list_layouts: bool,

    /// Print the module keys accepted in the config and exit.
    #[arg(long, global = true)]
    pub list_modules: bool,

    /// Remove the package and public-IP cache and exit.
    #[arg(long, global = true)]
    pub clean_cache: bool,

    /// Back up the config currently in use, including its theme and
    /// config-roulette routes.
    #[arg(long, global = true)]
    pub backup: bool,

    /// Restore the most recent config backup.
    #[arg(long, global = true)]
    pub restore: bool,

    /// Print benchmark timings for info collection.
    #[arg(long, global = true)]
    pub benchmark: bool,

    /// Pin an animated fetch at the top of the terminal.
    #[arg(long, global = true)]
    pub daemon: bool,

    /// Stop the animated-logo daemon and exit.
    #[arg(long, global = true)]
    pub daemon_stop: bool,

    /// Disable the live stats daemon (`daemon_live` in config) from the
    /// terminal.
    #[arg(long, global = true)]
    pub no_daemon_live: bool,

    /// Stop the running live stats daemon.
    #[arg(long, global = true)]
    pub daemon_live_stop: bool,

    /// Force hot reload in the live stats daemon (equivalent to
    /// `"daemon_live_reload": true` in the config).
    #[arg(long, global = true)]
    pub daemon_live_reload: bool,

    /// Emit machine-readable JSON.
    #[arg(long, global = true)]
    pub json: bool,

    /// Print only specific module keys. Repeat the flag or use commas:
    /// `--get os,cpu --get memory`.
    #[arg(long = "get", global = true, value_delimiter = ',', action = clap::ArgAction::Append)]
    pub get: Vec<String>,

    /// Override the rendered module list with a comma-separated key list.
    #[arg(long = "modules", alias = "only", global = true)]
    pub modules: Option<String>,

    /// Control color output.
    #[arg(long, global = true, value_enum, default_value_t = ColorChoice::Auto)]
    pub color: ColorChoice,

    /// Disable colors; same as `--color never`.
    #[arg(long, global = true)]
    pub no_color: bool,

    /// Disable network access (public IP, catalogs, update checks, logo fetch).
    #[arg(long, global = true)]
    pub offline: bool,

    /// Bypass the package/public-IP cache for this run.
    #[arg(long, global = true)]
    pub no_cache: bool,

    /// Suppress informational output.
    #[arg(long, global = true)]
    pub quiet: bool,

    /// Print extra diagnostics.
    #[arg(long, global = true)]
    pub verbose: bool,

    /// Log level: off, error, warn, info, debug or trace. Overrides
    /// --quiet/--verbose.
    #[arg(long, global = true, value_enum)]
    pub log_level: Option<LogLevel>,

    /// Emit logs as JSON lines on stderr.
    #[arg(long, global = true)]
    pub log_json: bool,

    /// Render the fetched modules with a template file (`{{key}}`).
    #[arg(long, global = true)]
    pub template: Option<String>,

    /// Render the fetched modules with an inline template (`{{key}}`).
    #[arg(long, global = true)]
    pub format: Option<String>,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ColorChoice {
    #[default]
    Auto,
    Always,
    Never,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LogLevel {
    Off,
    Error,
    Warn,
    #[default]
    Info,
    Debug,
    Trace,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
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
    /// Manage local and remote themes.
    Theme {
        #[command(subcommand)]
        action: ThemeCommands,
    },
    /// Browse and preview the ASCII logo catalog.
    Logo {
        #[command(subcommand)]
        action: LogoCommands,
    },
    /// Manage intro effects.
    #[command(alias = "effect")]
    Effects {
        #[command(subcommand)]
        action: AddonCommands,
    },
    /// Manage any addon kind with one command family.
    Addon {
        #[arg(value_enum)]
        kind: AddonKindArg,
        #[command(subcommand)]
        action: AddonCommands,
    },
    /// WebAssembly guest tooling: inspect artifacts, run them with a raw JSON
    /// request and print the component protocol.
    Wasm {
        #[command(subcommand)]
        action: WasmCommands,
    },
    /// Check for a newer xfetch release and install it.
    Update {
        /// Only check; exit with code 1 when a newer release exists.
        #[arg(long)]
        check: bool,
        /// Install the prebuilt release in place, even for local builds
        /// (Unix and Windows).
        #[arg(long)]
        prebuilt: bool,
        /// Directory holding the xfetch binary to replace (with --prebuilt).
        #[arg(long, value_name = "DIR")]
        bin_dir: Option<String>,
        /// Assume yes for confirmation prompts.
        #[arg(long, short = 'y')]
        yes: bool,
        /// Restore the previous binary from the update backup.
        #[arg(long)]
        rollback: bool,
    },
    /// Diagnose the installation, configuration, terminal and addons.
    Doctor {
        /// Also check remote catalog and update endpoints.
        #[arg(long)]
        network: bool,
        /// Apply safe automatic fixes for common problems.
        #[arg(long)]
        fix: bool,
        /// Run the info collection benchmark and include it in the report.
        #[arg(long)]
        bench: bool,
        /// Print a preview of the configured logo/image in a TTY.
        #[arg(long)]
        image: bool,
    },
    /// List the module keys accepted in the config.
    Modules,
    /// Inspect or edit the configuration.
    Config {
        #[command(subcommand)]
        action: ConfigCommands,
    },
    /// Generate shell completions.
    Completions {
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },
    /// Render the man page.
    Man {
        /// Write the page to this path instead of stdout.
        #[arg(long, value_name = "PATH")]
        output: Option<String>,
    },
    /// Print the JSON Schema for the CLI machine-readable outputs.
    Schema {
        #[arg(value_enum, default_value_t = SchemaKind::All)]
        kind: SchemaKind,
    },
    /// Print the resolved config, addon, cache and data paths.
    Paths,
    /// Print the platform, terminal, environment and runtime settings.
    Env,
    /// Print build information and enabled features.
    #[command(name = "build-info")]
    BuildInfo,
    /// Remove the xfetch binary and optionally its config, cache and data.
    #[command(name = "self-uninstall")]
    SelfUninstall {
        /// Also remove config, cache and data.
        #[arg(long)]
        purge: bool,
        /// Skip the confirmation prompt.
        #[arg(long, short)]
        yes: bool,
    },
    /// Invoke an installed layer. Unknown top-level commands are resolved as
    /// layers, so this variant is normally filled automatically.
    #[command(external_subcommand)]
    External(Vec<String>),
}

use clap::Parser;
#[derive(Parser, Debug)]
#[command(name = "xfetch", author, version, about, long_about = None, after_help = "Examples:\n  xfetch\n  xfetch --json\n  xfetch --share\n  xfetch --share --json\n  xfetch --tui\n  xfetch --get os,cpu,memory\n  xfetch --modules os,kernel,cpu --layout compact\n  xfetch --config ~/.config/xfetch/config.jsonc\n  xfetch --gen-config\n  xfetch --gen-config --layout tree\n  xfetch --list-layouts\n  xfetch --list-modules\n  xfetch --clean-cache\n  xfetch --daemon\n  xfetch --daemon-stop\n  xfetch doctor\n  xfetch doctor --json --network\n  xfetch modules --json\n  xfetch config validate\n  xfetch config print\n  xfetch config get layout\n  xfetch config set layout right\n  xfetch completions zsh\n  xfetch man\n  xfetch addon plugin install animate-logo\n  xfetch plugin install animate-logo\n  xfetch plugin install --all\n  xfetch plugin update --all --check\n  xfetch plugin rollback animate-logo\n  xfetch plugin list --verbose\n  xfetch plugin info animate-logo\n  xfetch plugin search logo\n  xfetch plugin remove animate-logo\n  xfetch effects install decrypt\n  xfetch extension install config-roulette\n  xfetch layer install demo\n  xfetch install wasm\n  xfetch demo -- hello\n  xfetch theme list\n  xfetch theme set dracula\n  xfetch theme remove dracula\n  xfetch theme export my-theme\n  xfetch update --check\n  xfetch update")]
pub struct Cli {
    /// Print a plain report for sharing, hiding sensitive modules.
    #[arg(long)]
    pub share: bool,
    /// Open the interactive configuration preview.
    #[arg(long)]
    pub tui: bool,
    #[command(subcommand)]
    pub command: Option<super::commands::Commands>,
    /// Path to the configuration file to use.
    #[arg(short, long, global = true)]
    pub config: Option<String>,
    /// Generate a starter config file and exit.
    #[arg(long, global = true)]
    pub gen_config: bool,
    /// Logo to embed in the generated config, overriding the detected OS/distro (e.g. `--logo arch`, `--logo windows-11`). Only used with `--gen-config`; requires network access to the logos catalog.
    #[arg(long, global = true)]
    pub logo: Option<String>,
    /// Layout name. Overrides the configured layout at runtime; with `--gen-config` it selects the generated layout instead.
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
    /// Back up the config currently in use, including its theme and config-roulette routes.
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
    /// Disable the live stats daemon (`daemon_live` in config) from the terminal.
    #[arg(long, global = true)]
    pub no_daemon_live: bool,
    /// Stop the running live stats daemon.
    #[arg(long, global = true)]
    pub daemon_live_stop: bool,
    /// Force hot reload in the live stats daemon (equivalent to `"daemon_live_reload": true` in the config).
    #[arg(long, global = true)]
    pub daemon_live_reload: bool,
    /// Emit machine-readable JSON.
    #[arg(long, global = true)]
    pub json: bool,
    /// Print only specific module keys. Repeat the flag or use commas: `--get os,cpu --get memory`.
    #[arg(long = "get", global = true, value_delimiter = ',', action = clap::ArgAction::Append)]
    pub get: Vec<String>,
    /// Override the rendered module list with a comma-separated key list.
    #[arg(long = "modules", alias = "only", global = true)]
    pub modules: Option<String>,
    /// Control color output.
    #[arg(long, global = true, value_enum, default_value_t = super::enums::ColorChoice::Auto)]
    pub color: super::enums::ColorChoice,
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
    /// Log level: off, error, warn, info, debug or trace. Overrides --quiet/--verbose.
    #[arg(long, global = true, value_enum)]
    pub log_level: Option<super::enums::LogLevel>,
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

use clap::Subcommand;

use crate::cli::args::config::ConfigCommands;
use crate::cli::args::misc::SchemaKind;

#[derive(Subcommand, Debug)]
pub enum OperationCommands {
    /// Check for a newer xfetch release and install it.
    Update {
        /// Only check; exit with code 1 when a newer release exists.
        #[arg(long)]
        check: bool,
        /// Install the prebuilt release in place, even for local builds (Unix and Windows).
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
}

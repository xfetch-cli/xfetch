use clap::Subcommand;

#[derive(Subcommand, Debug)]
pub enum ConfigCommands {
    /// Parse the config file and validate its schema.
    Validate,
    /// Print the resolved config (defaults, theme, extensions and overrides).
    Print {
        /// Print the config file as stored instead of the resolved config.
        #[arg(long)]
        raw: bool,
    },
    /// Print one value by dotted key path.
    Get { key: String },
    /// Set one value. Dotted paths and array indices are supported.
    Set { key: String, value: String },
    /// Remove one value by dotted key path.
    Unset { key: String },
    /// Replace the config with the built-in defaults after a safety backup.
    Reset {
        /// Skip the confirmation prompt.
        #[arg(long, short)]
        yes: bool,
    },
    /// Open the config in $VISUAL or $EDITOR after a safety backup.
    Edit,
    /// List saved config backups.
    Backups,
    /// Delete old backups, keeping the newest N.
    Prune {
        /// Number of backups to keep.
        #[arg(long, default_value_t = 5)]
        keep: usize,
        /// Print what would be deleted without removing files.
        #[arg(long)]
        dry_run: bool,
    },
    /// Back up the config currently in use.
    Backup {
        /// Write to this file or directory instead of the default backup directory.
        #[arg(long, value_name = "PATH")]
        output: Option<String>,
        /// Include installed addon artifacts, manifests and receipts.
        #[arg(long)]
        with_addons: bool,
        /// Compress the backup with gzip.
        #[arg(long)]
        compress: bool,
        /// Encrypt the backup with a passphrase.
        #[arg(long)]
        encrypt: bool,
        /// Read the backup passphrase from this file instead of
        /// XFETCH_BACKUP_PASSPHRASE.
        #[arg(long, value_name = "PATH")]
        passphrase_file: Option<String>,
    },
    /// Restore a config backup.
    Restore {
        /// Backup file (or directory) to restore. Defaults to the latest backup.
        #[arg(long, value_name = "PATH")]
        from: Option<String>,
        /// Print what would be restored without writing files.
        #[arg(long)]
        dry_run: bool,
        /// Remap files under the original config directory into this root.
        #[arg(long, value_name = "DIR")]
        root: Option<String>,
        /// Allow restoring files outside the xfetch config directory.
        /// Unsafe for untrusted backups; cannot be combined with --root.
        #[arg(long)]
        allow_external_paths: bool,
        /// Read the backup passphrase from this file instead of
        /// XFETCH_BACKUP_PASSPHRASE.
        #[arg(long, value_name = "PATH")]
        passphrase_file: Option<String>,
    },
}

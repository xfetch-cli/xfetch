use clap::Subcommand;

mod addons;
mod catalog;
mod operations;
mod packages;

pub use addons::AddonFamilyCommands;
pub use catalog::CatalogCommands;
pub use operations::OperationCommands;
pub use packages::PackageCommands;

#[derive(Subcommand, Debug)]
pub enum Commands {
    #[command(flatten)]
    Addons(AddonFamilyCommands),

    #[command(flatten)]
    Catalog(CatalogCommands),

    #[command(flatten)]
    Packages(PackageCommands),

    #[command(flatten)]
    Operations(OperationCommands),

    /// Invoke an installed layer. Unknown top-level commands are resolved as
    /// layers, so this variant is normally filled automatically.
    #[command(external_subcommand)]
    External(Vec<String>),
}

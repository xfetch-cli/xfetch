mod all;
mod catalog;
mod finish;
mod installer;
mod layer;
mod prebuilt;
mod report;
mod request;
mod run;

pub(super) use request::AddonInstallRequest;
pub(super) use run::install_addon;

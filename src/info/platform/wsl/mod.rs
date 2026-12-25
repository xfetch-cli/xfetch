//! WSL-specific OS presentation.
//!
//! WSL runs on a Linux kernel, so this folder is compiled alongside `linux/`
//! and dispatched at runtime (there is no `cfg` that selects it): the kernel
//! announces itself in `/proc/version`, which works for every distro inside
//! WSL (Ubuntu, Debian, Arch, openSUSE, Alpine WSL, ...).

mod detect;
mod model;
mod render;

pub use detect::is_wsl;
pub use model::WslStyle;
pub use render::decorate_os;

#[cfg(test)]
mod tests;

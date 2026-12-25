mod display;
mod fields;
mod powershell;
mod probe;

pub use fields::gpu_fields;
pub use probe::get_gpu_info;

#[cfg(test)]
use display::display_adapters;
#[cfg(test)]
use powershell::parse_gpu_names;

#[cfg(test)]
mod tests;

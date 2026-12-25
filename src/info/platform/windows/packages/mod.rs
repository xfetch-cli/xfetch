mod probe;
mod scoop;

pub use probe::get_packages_breakdown;

#[cfg(test)]
use scoop::count_app_dirs;

#[cfg(test)]
mod tests;

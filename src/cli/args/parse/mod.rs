mod command;
mod entry;
mod globals;
mod help;

pub use entry::parse_args;

#[cfg(test)]
mod tests;

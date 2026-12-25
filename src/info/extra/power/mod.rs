//! Power-supply inventory formatting (batteries, UPS, mains, USB, wireless).

mod render;

pub(crate) use render::format_supplies;

#[cfg(test)]
use render::format_supply;
#[cfg(test)]
use sinf::hardware::{PowerSupply, PowerSupplyKind};

#[cfg(test)]
mod tests;

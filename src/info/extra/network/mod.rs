//! Network link details and neighbour discovery.

mod link;
mod neighbor;

pub(crate) use link::links_probe;
pub(crate) use neighbor::neighbors_probe;

#[cfg(test)]
use super::util::human_bandwidth;
#[cfg(test)]
use neighbor::format_neighbor;
#[cfg(test)]
use sinf::network::Neighbor;

#[cfg(test)]
mod tests;

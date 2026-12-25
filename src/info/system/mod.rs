mod info;
mod network;
mod public_ip;
mod wifi;

pub use info::{get_host_name, get_kernel_info, get_os_info, get_uptime_info};
pub use network::{get_dns_info, get_ipv6_info, get_local_ip_info, get_network_interfaces_info};
pub use public_ip::get_public_ip_info;
pub use wifi::get_wifi_info;

#[cfg(test)]
use public_ip::parse_public_ip;
#[cfg(test)]
use sinf::network::WirelessInfo;
#[cfg(test)]
use wifi::{format_wireless, sanitize_display};

#[cfg(test)]
mod tests;

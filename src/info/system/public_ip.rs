use std::net::IpAddr;
use std::sync::LazyLock;
use std::thread;
use std::time::Duration;
use ureq::Agent;

const PUBLIC_IP_HOSTS: [&str; 3] = ["ifconfig.me", "api.ipify.org", "icanhazip.com"];

/// Shared HTTPS agent: one TLS client for all hosts/threads.
/// No redirects: the IP endpoints serve the address directly, and a
/// redirect to plaintext HTTP would silently downgrade the request.
static AGENT: LazyLock<Agent> = LazyLock::new(|| {
    let config = Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(3)))
        .timeout_per_read(Some(Duration::from_secs(5)))
        .max_redirects(0)
        .build();
    config.into()
});

/// Validates the response body is a real IP address. Stricter than the old
/// `contains('<')` heuristic: HTML error pages, empty bodies and arbitrary
/// text are all rejected instead of being surfaced as the public IP.
pub(super) fn parse_public_ip(body: &str) -> Option<IpAddr> {
    let candidate = body.trim().lines().next()?.trim();
    if candidate.is_empty() || candidate.len() > 45 {
        return None;
    }
    candidate.parse::<IpAddr>().ok()
}

fn fetch_public_ip_from(host: &str) -> Option<String> {
    // Cap the body at 64 bytes: a public IP is at most 45 chars.
    let mut response = AGENT.get(&format!("https://{host}/")).call().ok()?;
    let body = response
        .body_mut()
        .with_config()
        .limit(64)
        .read_to_string()
        .ok()?;
    parse_public_ip(&body).map(|ip| ip.to_string())
}

pub fn get_public_ip_info(enabled: bool) -> String {
    if !enabled {
        return "N/A".to_string();
    }
    // All hosts in parallel: offline systems used to pay 3 s per host
    // sequentially (up to 9 s), now the timeout applies once.
    let ip = thread::scope(|s| {
        let handles: Vec<_> = PUBLIC_IP_HOSTS
            .iter()
            .map(|host| s.spawn(move || fetch_public_ip_from(host)))
            .collect();
        handles.into_iter().find_map(|h| h.join().ok().flatten())
    });
    ip.unwrap_or_else(|| "N/A".to_string())
}

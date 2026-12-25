use crate::cache;
use crate::info::types::unknown;
use std::time::Duration;

pub(super) fn packages(enabled: bool) -> Option<String> {
    if enabled {
        cache::get("packages", Duration::from_secs(300))
    } else {
        None
    }
}

pub(super) fn public_ip(enabled: bool) -> Option<String> {
    if enabled {
        cache::get("public_ip", Duration::from_secs(300))
    } else {
        None
    }
}

pub(super) fn resolve_packages(
    cached: Option<String>,
    fresh: Option<(String, Vec<(String, String)>)>,
    cache_enabled: bool,
) -> (String, Vec<(String, String)>) {
    match cached {
        Some(json) => serde_json::from_str(&json).unwrap_or_else(|_| (unknown(), Vec::new())),
        None => match fresh {
            Some((p, b)) => {
                // A failed probe (timeout, error) yields "Unknown"; never let
                // that mask real package managers for the whole cache TTL.
                if cache_enabled
                    && !b.is_empty()
                    && let Ok(json) = serde_json::to_string(&(&p, &b))
                {
                    cache::set("packages", &json);
                }
                (p, b)
            }
            None => (unknown(), Vec::new()),
        },
    }
}

pub(super) fn resolve_public_ip(
    cached: Option<String>,
    fresh: Option<String>,
    cache_enabled: bool,
) -> String {
    match cached {
        Some(ip) => ip,
        None => match fresh {
            Some(ip) => {
                if cache_enabled {
                    cache::set("public_ip", &ip);
                }
                ip
            }
            None => "N/A".to_string(),
        },
    }
}

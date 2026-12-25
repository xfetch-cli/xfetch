use sinf::system::System;

pub(crate) fn probe(sys: Option<&System>) -> String {
    match sys.and_then(|sys| sys.cgroup_details()) {
        Some(details) => super::render::format_details(&details),
        None => "N/A".to_string(),
    }
}

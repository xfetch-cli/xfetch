use sinf::system::System;

use crate::info::b_to_gib;

pub fn get_memory_info(sys: &System) -> String {
    let total = b_to_gib(sys.total_memory());
    let used = b_to_gib(sys.used_memory());
    let percent = (used / total) * 100.0;
    format!("{:.2} GiB / {:.2} GiB ({:.0}%)", used, total, percent)
}

pub fn get_swap_info(sys: &System) -> String {
    let total = b_to_gib(sys.total_swap());
    let used = b_to_gib(sys.used_swap());
    if total == 0.0 {
        return "0 B / 0 B (0%)".to_string();
    }
    let percent = (used / total) * 100.0;
    format!("{:.2} GiB / {:.2} GiB ({:.0}%)", used, total, percent)
}

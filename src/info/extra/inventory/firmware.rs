use super::super::util::{join_limited, opt};
use sinf::hardware::{Bios, Board, Chassis, Hardware};

pub(crate) fn format(hardware: &Hardware) -> String {
    let mut parts = Vec::new();
    if let Some(bios) = &hardware.bios
        && let Some(text) = format_bios(bios)
    {
        parts.push(format!("BIOS {text}"));
    }
    if let Some(board) = &hardware.board
        && let Some(text) = format_board(board)
    {
        parts.push(format!("board {text}"));
    }
    if let Some(chassis) = &hardware.chassis
        && let Some(text) = format_chassis(chassis)
    {
        parts.push(format!("chassis {text}"));
    }
    if parts.is_empty() {
        "N/A".to_string()
    } else {
        join_limited(parts, 3)
    }
}

fn format_bios(bios: &Bios) -> Option<String> {
    let vendor = opt(bios.vendor.as_deref());
    let version = opt(bios.version.as_deref());
    let date = opt(bios.release_date.as_deref());
    let parts: Vec<String> = [vendor, version, date].into_iter().flatten().collect();
    (!parts.is_empty()).then(|| parts.join(" "))
}

fn format_board(board: &Board) -> Option<String> {
    let values: Vec<String> = [
        opt(board.vendor.as_deref()),
        opt(board.name.as_deref()),
        opt(board.version.as_deref()),
    ]
    .into_iter()
    .flatten()
    .collect();
    (!values.is_empty()).then(|| values.join(" "))
}

fn format_chassis(chassis: &Chassis) -> Option<String> {
    let values: Vec<String> = [opt(chassis.vendor.as_deref()), opt(chassis.kind.as_deref())]
        .into_iter()
        .flatten()
        .collect();
    (!values.is_empty()).then(|| values.join(" "))
}

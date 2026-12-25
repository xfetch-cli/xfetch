use sinf::hardware::{Bios, Board, Chassis};

pub(super) fn bios() -> Bios {
    Bios {
        vendor: Some("Acme".to_string()),
        version: Some("1.2".to_string()),
        release_date: Some("2026-01-02".to_string()),
    }
}

pub(super) fn board() -> Board {
    Board {
        vendor: Some("Acme".to_string()),
        name: Some("BoardX".to_string()),
        version: Some("rev1".to_string()),
        serial: Some("secret".to_string()),
        asset_tag: None,
    }
}

pub(super) fn chassis() -> Chassis {
    Chassis {
        vendor: Some("Acme".to_string()),
        kind: Some("Laptop".to_string()),
        serial: Some("secret".to_string()),
        asset_tag: None,
    }
}

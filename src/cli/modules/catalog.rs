use super::entries::core::CORE;
use super::entries::hardware::HARDWARE;
use super::entries::system::SYSTEM;
use super::model::ModuleInfo;

const TOTAL: usize = CORE.len() + HARDWARE.len() + SYSTEM.len();

const fn assemble() -> [ModuleInfo; TOTAL] {
    let mut out = [ModuleInfo {
        key: "",
        description: "",
        platforms: "",
    }; TOTAL];
    let mut index = 0;
    let mut source = 0;
    while source < CORE.len() {
        out[index] = CORE[source];
        index += 1;
        source += 1;
    }
    let mut source = 0;
    while source < HARDWARE.len() {
        out[index] = HARDWARE[source];
        index += 1;
        source += 1;
    }
    let mut source = 0;
    while source < SYSTEM.len() {
        out[index] = SYSTEM[source];
        index += 1;
        source += 1;
    }
    out
}

const DATA: [ModuleInfo; TOTAL] = assemble();

/// Canonical module keys accepted in `modules`. Keep this list in sync with
/// `ui::nodes::get_module_value` and the documentation tables.
pub const MODULES: &[ModuleInfo] = &DATA;

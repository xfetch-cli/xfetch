use super::*;
use std::time::Duration;

// Pack pointer layout is stable.
#[test]
fn pack_pointer_layout_is_stable() {
    let packed = pack_pointer(0x1234, 0x56);
    assert_eq!(packed as u64 & 0xffff_ffff, 0x1234);
    assert_eq!((packed as u64 >> 32) as u32, 0x56);
}

// Timeout helper handles zero duration.
#[test]
fn timeout_helper_handles_zero_duration() {
    assert_eq!(engine::deadline_ticks(Duration::from_millis(0)), 2);
}

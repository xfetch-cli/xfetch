use super::super::block::LiveBlock;
use std::time::Duration;

const POLL_MS: u64 = 100;

pub(super) fn refresh_interval(block: &LiveBlock) -> Duration {
    let default_refresh = crate::info::platform::windows::live::DEFAULT_LIVE_REFRESH_SECS;
    Duration::from_secs(
        block
            .config
            .daemon_live_refresh
            .unwrap_or(default_refresh)
            .max(1),
    )
}

pub(super) fn sleep_ms(block: &LiveBlock, frame_index: usize, animated: bool) -> u64 {
    if animated {
        block.frames[frame_index].delay_ms.max(1)
    } else {
        POLL_MS
    }
}

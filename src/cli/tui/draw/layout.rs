//! Vertical layout metrics for the preview and options panes.

pub(crate) fn preview_height(height: usize) -> usize {
    let max = height.saturating_sub(8).max(5);
    (height * 55 / 100).clamp(5, max)
}

pub(crate) fn options_height(height: usize) -> usize {
    let top = 1 + preview_height(height) + 1;
    height.saturating_sub(1).saturating_sub(top)
}

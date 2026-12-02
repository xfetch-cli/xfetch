/// Preferred preview logo width in terminal cells for Unix/macOS terminals.
pub(crate) fn logo_width_cells(term_width: usize, max: usize) -> usize {
    let preferred = (term_width / 4).clamp(8, 32);
    preferred.min(max).max(1)
}

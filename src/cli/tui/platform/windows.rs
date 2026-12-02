/// Windows consoles usually have a coarser cell grid; keep the preview logo
/// narrower than on Unix so the content column keeps enough room.
pub(crate) fn logo_width_cells(term_width: usize, max: usize) -> usize {
    let preferred = (term_width / 5).clamp(8, 24);
    preferred.min(max).max(1)
}

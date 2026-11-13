//! An overrunning section is paid first from its header: the header may list names only up to the length the file was funded for.
use super::section_cost;
pub(crate) fn overrun_header_limit(
    header: &str,
    body: &str,
    language: usize,
    remaining_render: usize,
    overhead: impl FnOnce() -> usize,
) -> Option<usize> {
    (section_cost(header, body, language) > remaining_render)
        .then(|| overhead().saturating_sub(2 + language + 11))
}

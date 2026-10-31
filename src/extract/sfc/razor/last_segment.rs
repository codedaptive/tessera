//! `last_segment`: the fork's `RazorExtractor.lastSegment`.

/// What follows the last `.` of `name` (`App.ViewModels.RegisterModel` gives `RegisterModel`); all of it without one.
pub(crate) fn last_segment(name: &[u8]) -> &[u8] {
    name.iter().rposition(|&b| b == b'.').map_or(name, |dot| &name[dot + 1..])
}

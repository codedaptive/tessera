//! `blank_span`: the fork's `blank` in `src/extraction/razor-script.ts`.

/// Blank the UTF-16 span, keeping carriage returns and newlines at their offsets.
pub(crate) fn blank_span(out: &mut [u16], from: usize, to: usize) {
    for unit in &mut out[from..to] {
        if !matches!(*unit, 10 | 13) {
            *unit = u16::from(b' ');
        }
    }
}

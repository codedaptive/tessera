//! `apply_edits`: pascal-preparse.ts:964-979.

use super::chars::{CR, LF, SPACE};

/// `s` with every `[from, to)` range in `ranges` blanked to spaces, line feeds and carriage returns kept, and every
/// `[from, to, word]` in `words` written over by its word, padded with spaces. Edits apply in order of their start,
/// words before ranges at the same start; where one overlaps an earlier one, only its part past the earlier one's end
/// is blanked, and its word is written only when it starts there and fits.
pub(crate) fn apply_edits(s: &[u16], ranges: &[(usize, usize)], words: &[(usize, usize, &'static str)]) -> Vec<u16> {
    let mut edits = words.to_vec();
    edits.extend(ranges.iter().map(|&(from, to)| (from, to, "")));
    edits.sort_by_key(|&(start, _, _)| start);
    let mut out = Vec::with_capacity(s.len());
    let mut last = 0;
    for (start, to, word) in edits {
        let to = to.min(s.len());
        let from = start.max(last);
        if to <= from {
            continue;
        }
        let written: Vec<u16> =
            if from == start && word.len() <= to - from { word.encode_utf16().collect() } else { Vec::new() };
        out.extend_from_slice(&s[last..from]);
        out.extend_from_slice(&written);
        out.extend(s[from + written.len()..to].iter().map(|&c| if c == LF || c == CR { c } else { SPACE }));
        last = to;
    }
    out.extend_from_slice(&s[last..]);
    out
}

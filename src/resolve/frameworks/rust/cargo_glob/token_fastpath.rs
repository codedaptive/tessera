/// parse.js 606 uses a second, simpler fast path when no structural tokens occur.
pub(super) fn token_fastpath(input: &[u16]) -> bool {
    !matches!(input.first(), Some(42 | 33))
        && !input
            .iter()
            .any(|u| matches!(u, 47 | 40 | 41 | 91 | 93 | 123 | 125 | 34))
}

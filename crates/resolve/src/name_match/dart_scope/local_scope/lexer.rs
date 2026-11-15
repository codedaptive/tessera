//! `Lexer`: the state of `blank_dart_literals`'s scan.

/// The scan's state: the string being read (its quote), whether it is raw, and the strings an interpolation was
/// opened from, innermost last, each with the brace depth inside its interpolation.
pub(super) struct Lexer<'a> {
    pub(super) source: &'a str,
    pub(super) out: Vec<u8>,
    pub(super) quote: Option<&'static [u8]>,
    pub(super) raw: bool,
    pub(super) suspended: Vec<(&'static [u8], usize)>,
}

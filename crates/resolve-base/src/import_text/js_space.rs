//! `JS_SPACE`: JavaScript's whitespace as a regex class.

/// JavaScript's `\s` (and what `String.prototype.trim` strips), spelled out because Rust's `\s` is Unicode
/// White_Space: that adds U+0085 and leaves out U+FEFF.
pub(super) const JS_SPACE: &str = r"[\t\n\x0B\x0C\r \x{A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]";

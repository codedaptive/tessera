//! JavaScript's `text.slice(0, n)`, which counts UTF-16 code units, for nix.ts's 100-unit signatures.

/// The first `units` UTF-16 code units of `text`; a surrogate pair cut in half leaves U+FFFD where JavaScript keeps
/// the lone surrogate.
pub(crate) fn utf16_prefix(text: &str, units: usize) -> String {
    String::from_utf16_lossy(&text.encode_utf16().take(units).collect::<Vec<_>>())
}

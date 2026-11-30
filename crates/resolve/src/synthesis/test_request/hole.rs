//! `HOLE`: the stand-in for a computed piece of a request path (fork 4fdda779, frameworks/expo-router.ts:170).

/// One computed piece of a path (a concatenated operand, an interpolation, a Spring `{var}`): a character no URL
/// literal holds, so a segment containing it is a parameter and nothing else (4fdda779 expo-router.ts:170).
pub(super) const HOLE: char = '\u{0}';

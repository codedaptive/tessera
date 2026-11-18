//! An annotation read at an offset (fork 4fdda779 src/resolution/frameworks/java.ts:633: `{ args, end }`).

/// The text between an annotation's parentheses (empty when it has none) and the byte offset past it.
pub(super) struct Annotation<'a> {
    pub(super) args: &'a str,
    pub(super) end: usize,
}

//! `DartCode`: a Dart file's code as the chain reader reads it.

/// A Dart file's code with comments and string contents blanked (`blank_dart_code`), the byte offset where each line
/// starts, and the files of its library it names: its `part`s and the file it is `part of` (fork `DartCode`,
/// `name-matcher.ts:5453`). Paths are project-relative.
#[derive(Debug)]
pub(crate) struct DartCode {
    pub(crate) text: String,
    pub(crate) line_starts: Vec<usize>,
    pub(crate) parts: Vec<String>,
    pub(crate) part_of: Option<String>,
}

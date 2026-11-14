//! `LibraryCx`: what the Dart library model reads and where it keeps it.

use super::dart_libraries::DartLibraries;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;

/// The context, the resolver's file reads (`files.file`, one read per path), and the library model's memos, locked
/// for one question (`LibraryCx::with`).
pub(crate) struct LibraryCx<'a> {
    pub(crate) ctx: &'a dyn ResolutionContext,
    pub(crate) files: &'a ExactNameMemo,
    pub(crate) memo: &'a mut DartLibraries,
}

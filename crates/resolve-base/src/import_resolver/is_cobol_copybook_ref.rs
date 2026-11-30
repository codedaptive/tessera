//! `is_cobol_copybook_ref`: whether a reference is a COBOL `COPY` or `EXEC SQL INCLUDE` member (fork
//! `isCobolCopybookRef`, import-resolver.ts:1923-1925).

use crate::types::UnresolvedRef;
use ::shared::{EdgeKind, Language, ReferenceKind};

/// A COBOL `imports` reference names a copybook member, which resolves to a file or stays unresolved (a
/// compiler-supplied member such as `DFHAID`); it never links to a same-named symbol through the name matcher.
pub fn is_cobol_copybook_ref(r: &UnresolvedRef) -> bool {
    r.language == Language::Cobol && r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports)
}

//! `GoMemo`: everything the Go gate reads, kept for one resolver run.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::scope::GoScopes;
use super::{GoPackages, GoQualification};

/// The Go gate's memos for one `ResolutionContext`: package lookups, scope indexes, each reference's qualification
/// keyed by file, line, column and name (the fork keeps one map per context, `GO_QUALIFIERS`,
/// `src/resolution/name-matcher.ts:3089, 3100-3104`), and each file's `package` clause (`GO_PACKAGE_CLAUSES`,
/// `src/resolution/name-matcher.ts:26365`). `clear` empties all four after the files change.
#[derive(Default)]
pub(crate) struct GoMemo {
    pub(crate) packages: GoPackages,
    pub(super) scopes: GoScopes,
    pub(super) qualifications: RefCell<HashMap<String, GoQualification>>,
    pub(super) package_clauses: RefCell<HashMap<String, Option<Rc<str>>>>,
}

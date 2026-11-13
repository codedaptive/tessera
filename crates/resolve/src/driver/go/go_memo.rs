//! `GoMemo`: everything the Go gate reads, kept for one resolver run.

use std::cell::RefCell;
use std::collections::HashMap;

use super::scope::GoScopes;
use super::{GoPackages, GoQualification};

/// The Go gate's memos for one `ResolutionContext`: package lookups, scope indexes, and each reference's
/// qualification keyed by file, line, column and name (the fork keeps the last per context, `GO_QUALIFIERS`,
/// `src/resolution/name-matcher.ts:3101-3105`). `clear` empties all three after the files change.
#[derive(Default)]
pub(crate) struct GoMemo {
    pub(super) packages: GoPackages,
    pub(super) scopes: GoScopes,
    pub(super) qualifications: RefCell<HashMap<String, GoQualification>>,
}

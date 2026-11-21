//! `defined_by_includer`: the type a header names and only a source file including it defines.

use std::collections::HashSet;

use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

/// The fork's `definedByIncluder` (cpp-supertypes.ts:189-205).
pub(super) fn defined_by_includer(
    path: &str,
    scope: &str,
    ctx: &dyn ResolutionContext,
    includers_of_file: &HashSet<String>,
) -> Option<Node> {
    todo!()
}

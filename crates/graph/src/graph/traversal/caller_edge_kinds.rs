//! The edge kinds that make one node a caller of another.

use ::shared::EdgeKind;

/// What `get_callers`, `get_callees` and `get_call_sites` follow: the fork's `CALL_EDGE_KINDS`
/// (src/graph/traversal.ts:40, 4fdda779), which has no target filter. `instantiates` is in: constructing a class
/// calls its constructor, so the construction site is a caller of the class (fork #774); `navigates` is the fork's
/// too. Of the edges followed, a `references` edge into a type or a value (constant, variable, enum member) target
/// is then dropped by `counts_as_call` unless it is an `fnRef` callback.
pub(super) const CALLER_EDGE_KINDS: [EdgeKind; 5] = [
    EdgeKind::Calls,
    EdgeKind::References,
    EdgeKind::Imports,
    EdgeKind::Instantiates,
    EdgeKind::Navigates,
];

//! `inside_of`: the own-span test (fork orphans.ts `insideOf`, `spanInside`, `hasAncestor`).

use super::run_state::RunState;
use super::span::Span;
use super::OrphanNode;
use std::collections::{HashMap, HashSet};

/// Whether the node `id`, in `path` with `span`, is inside `s`: it is `s`; or it is in `s`'s file and its span lies
/// inside `s`'s by line, then column, at both ends; or `s` is its ancestor over `contains` edges (as far as the run has
/// read the ancestry). Two declarations on one line, neither holding the other, are siblings.
pub(super) fn inside_of(st: &RunState<'_>, s: &OrphanNode, id: &str, path: &str, span: &Span) -> bool {
    let own = Span { start_line: s.start_line, start_column: s.start_column, end_line: s.end_line, end_column: s.end_column };
    id == s.id || (path == s.path && span_inside(span, &own)) || has_ancestor(&st.parents, &s.id, id)
}

/// Whether `inner` lies inside `outer` (a span holds itself), comparing (line, column) at both ends.
fn span_inside(inner: &Span, outer: &Span) -> bool {
    (outer.start_line, outer.start_column) <= (inner.start_line, inner.start_column)
        && (inner.end_line, inner.end_column) <= (outer.end_line, outer.end_column)
}

/// Whether `ancestor` holds `id` over `contains` edges at any depth; a cycle ends at its first repeat.
fn has_ancestor(parents: &HashMap<String, Vec<String>>, ancestor: &str, id: &str) -> bool {
    let mut seen: HashSet<&str> = HashSet::from([id]);
    let mut stack = vec![id];
    while let Some(next) = stack.pop() {
        for parent in parents.get(next).into_iter().flatten() {
            if parent == ancestor {
                return true;
            }
            if seen.insert(parent) {
                stack.push(parent);
            }
        }
    }
    false
}

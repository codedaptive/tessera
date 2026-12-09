//! `not_found_completeness`: whether an answer for a symbol not found may be missing it.

use ::store::reference_tail::reference_name_tail;
use ::store::StoreError;

use super::{reason_details, stored_not_indexed_count, unheld_paths, Completeness, ReasonKind};
use crate::handlers::symbols::unlinked_reference_sites;
use crate::project::IndexedProject;

/// The judgement of a callers or impact answer for `symbol` not found (SPEC-codegraph-server rules 45-47), its
/// reasons in rule 46's order: `unresolved` counts the failed references named `symbol` or its simple name
/// (`reference_name_tail`: `Widget::missing` also counts `missing`, as a found symbol is judged by its simple name),
/// each reference once (`unlinked_reference_sites`), named by `symbol`; and `not-indexed` counts store's failed-parse,
/// needs-reindex, no-extractor and fallback-read files, the last whole-tree walk's ignored paths and passed-over files
/// (`stored_not_indexed_count`) and the paths a sparse folder with no base does not hold (`unheld_paths`), since any
/// of these could hold the symbol. `incomplete-index` is added when
/// the answer finishes (`Completeness::add_state`). A failed read is returned for the caller to report.
pub fn not_found_completeness(project: &IndexedProject, symbol: &str) -> Result<Completeness, StoreError> {
    let mut judged = Completeness::default();
    let tail = reference_name_tail(symbol, None);
    let names: &[&str] = if tail == symbol { &[symbol] } else { &[symbol, &tail] };
    judged.add(reason_details(ReasonKind::Unresolved, unlinked_reference_sites(project, names)?.len(), &[symbol]));
    let store = project.graph().store();
    let not_indexed = stored_not_indexed_count(store, store)? + unheld_paths(project);
    judged.add(reason_details(ReasonKind::NotIndexed, not_indexed, &[]));
    Ok(judged)
}

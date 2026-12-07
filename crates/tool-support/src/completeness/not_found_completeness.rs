//! `not_found_completeness`: whether an answer for a symbol not found may be missing it.

use ::store::reference_tail::reference_name_tail;
use ::store::StoreError;

use super::{failed_parse_count, reason_details, Completeness, ReasonKind};
use crate::handlers::symbols::unlinked_reference_sites;
use crate::project::IndexedProject;

/// The judgement of a callers or impact answer for `symbol` not found (SPEC-codegraph-server rules 45-47), its
/// reasons in rule 46's order: `unresolved` counts the failed references named `symbol` or its simple name
/// (`reference_name_tail`: `Widget::missing` also counts `missing`, as a found symbol is judged by its simple name),
/// each reference once (`unlinked_reference_sites`), named by `symbol`; and `not-indexed` counts the files that failed
/// to parse (`failed_parse_count`), since either could hold the symbol. `incomplete-index` is added when the answer
/// finishes (`Completeness::add_state`). A failed read is returned for the caller to report.
pub fn not_found_completeness(project: &IndexedProject, symbol: &str) -> Result<Completeness, StoreError> {
    let mut judged = Completeness::default();
    let tail = reference_name_tail(symbol, None);
    let names: &[&str] = if tail == symbol { &[symbol] } else { &[symbol, &tail] };
    judged.add(reason_details(ReasonKind::Unresolved, unlinked_reference_sites(project, names)?.len(), &[symbol]));
    judged.add(reason_details(ReasonKind::NotIndexed, failed_parse_count(project.graph().store())?, &[]));
    Ok(judged)
}

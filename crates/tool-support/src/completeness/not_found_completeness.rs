//! `not_found_completeness`: whether an answer for a symbol not found may be missing it.

use ::store::StoreError;

use super::{failed_parse_count, reason_details, Completeness, ReasonKind};
use crate::handlers::symbols::unlinked_reference_sites;
use crate::project::IndexedProject;

/// The judgement of a callers or impact answer for `symbol` not found (SPEC-codegraph-server rules 45-47), its
/// reasons in rule 46's order: `unresolved` counts the failed references named `symbol`
/// (`unlinked_reference_sites`), and `not-indexed` counts the files that failed to parse (`failed_parse_count`), since
/// either could hold the symbol. `incomplete-index` is added when the answer finishes (`Completeness::add_state`). A
/// failed read is returned for the caller to report.
pub fn not_found_completeness(project: &IndexedProject, symbol: &str) -> Result<Completeness, StoreError> {
    let mut judged = Completeness::default();
    let unresolved = unlinked_reference_sites(project, &[symbol])?.len();
    judged.add(reason_details(ReasonKind::Unresolved, unresolved, &[symbol]));
    judged.add(reason_details(ReasonKind::NotIndexed, failed_parse_count(project.graph().store())?, &[]));
    Ok(judged)
}

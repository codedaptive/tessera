//! `classify`: the exclusions and the orphan rule over the added symbols (fork orphans.ts `findOrphans`, "classify").

use super::conforming_types::conforming_types;
use super::counted_uses::counted_uses;
use super::is_entry::is_entry;
use super::is_test::is_test;
use super::member_check::member_check;
use super::member_check_kind::MemberCheck;
use super::member_kinds::MEMBER_KINDS;
use super::run_state::RunState;
use super::suspect::Suspect;
use super::{is_guess, IncomingUse, OrphanNode};
use crate::report::{GuessEdge, GuessedEntry, OrphanEntry, OrphansReport};
use serde_json::Value;
use std::collections::HashSet;
use store::StoreError;

/// Names the constructor exclusion applies to.
const CONSTRUCTOR_NAMES: [&str; 4] = ["constructor", "init", "__init__", "new"];

/// Classifies each added symbol, in order: excluded as a test, an entry point, an implementation, or a constructor of
/// a used type (each counted in `report.excluded`); used, when it has a certain counted use (dropped); guessed, when
/// every counted use is a guess (pushed to `report.guessed` with those edges); else a suspect, returned for the
/// unresolved-reference and text-mention checks.
pub(super) fn classify(
    st: &mut RunState<'_>,
    added: &[OrphanNode],
    report: &mut OrphansReport,
) -> Result<Vec<Suspect>, StoreError> {
    let mut member_types = Vec::new();
    let mut seen = HashSet::new();
    for s in added.iter().filter(|s| MEMBER_KINDS.contains(&s.kind.as_str())) {
        member_types.extend(conforming_types(st, s).into_iter().map(|t| t.id).filter(|id| seen.insert(id.clone())));
    }
    let external_by_type = st.store.external_conformances(&member_types)?;
    let mut suspects = Vec::new();
    for s in added {
        if is_test(st, s)? {
            report.excluded.test += 1;
            continue;
        }
        if is_entry(st, s)? {
            report.excluded.entry += 1;
            continue;
        }
        let external_conformances = match member_check(st, s, &external_by_type)? {
            MemberCheck::Implementation => {
                report.excluded.implementation += 1;
                continue;
            }
            MemberCheck::Unproven(external) => external,
        };
        if CONSTRUCTOR_NAMES.contains(&s.name.as_str()) && used_container(st, s) {
            report.excluded.constructor += 1;
            continue;
        }
        let uses = counted_uses(st, s);
        let entry = OrphanEntry {
            id: s.id.clone(),
            name: s.name.clone(),
            kind: s.kind.clone(),
            path: s.path.clone(),
            span: format!("L{}-L{}", s.start_line, s.end_line),
            external_conformances,
        };
        if uses.is_empty() {
            suspects.push(Suspect { s: s.clone(), entry });
        } else if uses.iter().all(|u| is_guess(&u.kind, u.metadata.as_ref(), &u.source_path, &u.target_path)) {
            let edges = guess_edges(&uses);
            report.guessed.push(GuessedEntry {
                entry,
                edge_count: edges.len(),
                edges,
                unresolved: Vec::new(),
                mentions: Vec::new(),
                unresolved_count: 0,
                mention_count: 0,
            });
        }
    }
    Ok(suspects)
}

/// Whether one of `s`'s containing types has a counted use.
fn used_container(st: &mut RunState<'_>, s: &OrphanNode) -> bool {
    let types = st.containing.get(&s.id).cloned().unwrap_or_default();
    types.iter().any(|t| !counted_uses(st, t).is_empty())
}

/// The guessed uses as reported, by source path, then line, then source id. Each use was judged by `is_guess`
/// against its own target's file: a type's uses come from its whole Swift group.
fn guess_edges(uses: &[IncomingUse]) -> Vec<GuessEdge> {
    let mut edges: Vec<GuessEdge> = uses
        .iter()
        .map(|u| {
            let field = |key: &str| u.metadata.as_ref().and_then(|m| m.get(key));
            GuessEdge {
                source: u.source.clone(),
                source_name: u.source_name.clone(),
                source_path: u.source_path.clone(),
                line: u.line,
                kind: u.kind.clone(),
                resolved_by: field("resolvedBy").and_then(Value::as_str).map(str::to_string),
                confidence: field("confidence").and_then(Value::as_f64),
            }
        })
        .collect();
    edges.sort_by(|a, b| {
        a.source_path.cmp(&b.source_path).then(a.line.cmp(&b.line)).then_with(|| a.source.cmp(&b.source))
    });
    edges
}

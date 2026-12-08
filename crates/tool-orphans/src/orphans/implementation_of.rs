//! `implementation_of`: the implementation rules for a method or function, telling which one held (fork orphans.ts
//! `findOrphans`, the requirement rule, the indexed-conformance check and the external-conformance table). Its result
//! type, `Implementation`, is in implementation_kind.rs.

use super::conforming_types::conforming_types;
use super::counted_uses::counted_uses;
use super::implementation_kind::Implementation;
use super::implements_indexed::implements_indexed;
use super::member_kinds::MEMBER_KINDS;
use super::run_state::RunState;
use super::{external_requirements, last_segment, OrphanNode};
use std::collections::HashMap;
use store::StoreError;

/// Container kinds whose members are requirements.
const REQUIREMENT_CONTAINER_KINDS: [&str; 3] = ["interface", "trait", "protocol"];

/// The implementation rules for `s`, in order; only a method or function is checked. Requirement: a containing
/// interface, trait or protocol has a counted use (a guessed one counts); that container is returned. Indexed
/// conformance: `implements_indexed` over `s`'s conforming types. External conformance: the last segments of the
/// conforming types' failed `extends` / `implements` references (`external_by_type`), sorted and distinct; `s` is
/// `External` when `external_requirements` lists its name for one of them, else they are returned with `Unproven`.
pub(super) fn implementation_of(
    st: &mut RunState<'_>,
    s: &OrphanNode,
    external_by_type: &HashMap<String, Vec<String>>,
) -> Result<Implementation, StoreError> {
    if !MEMBER_KINDS.contains(&s.kind.as_str()) {
        return Ok(Implementation::Unproven(None));
    }
    let types = conforming_types(st, s);
    for t in st.containing.get(&s.id).cloned().unwrap_or_default() {
        if REQUIREMENT_CONTAINER_KINDS.contains(&t.kind.as_str()) && !counted_uses(st, &t).is_empty() {
            return Ok(Implementation::Requirement(t));
        }
    }
    if !types.is_empty() && implements_indexed(st, s, &types)? {
        return Ok(Implementation::Indexed);
    }
    let mut refs: Vec<String> =
        types.iter().flat_map(|t| external_by_type.get(&t.id).into_iter().flatten()).map(|r| last_segment(r)).collect();
    refs.sort();
    refs.dedup();
    if refs.is_empty() {
        return Ok(Implementation::Unproven(None));
    }
    let listed = refs
        .iter()
        .any(|r| external_requirements(&s.language, r).is_some_and(|names| names.contains(&s.name.as_str())));
    Ok(if listed { Implementation::External } else { Implementation::Unproven(Some(refs)) })
}

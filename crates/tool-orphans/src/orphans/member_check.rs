//! `member_check`: the implementation rules for a method or function (fork orphans.ts `findOrphans`, the
//! requirement rule, the indexed-conformance check and the external-conformance table). `MemberCheck` and
//! `member_check` share this file because their snake_case names are the same file name.

use super::conforming_types::conforming_types;
use super::counted_uses::counted_uses;
use super::implements_indexed::implements_indexed;
use super::member_kinds::MEMBER_KINDS;
use super::run_state::RunState;
use super::{external_requirements, last_segment, OrphanNode};
use std::collections::HashMap;
use store::StoreError;

/// Container kinds whose members are requirements.
const REQUIREMENT_CONTAINER_KINDS: [&str; 3] = ["interface", "trait", "protocol"];

/// What the implementation rules found for one candidate.
pub(super) enum MemberCheck {
    /// An implementation (or a requirement of a used container): excluded.
    Implementation,
    /// Not proven an implementation; with the external types its containing types conform to, when there are any.
    Unproven(Option<Vec<String>>),
}

/// The implementation rules for `s`, in order; only a method or function is checked. Requirement: a containing
/// interface, trait or protocol has a counted use (a guessed one counts). Indexed conformance: `implements_indexed`
/// over `s`'s conforming types. External conformance: the last segments of the conforming types' failed
/// `extends` / `implements` references (`external_by_type`), sorted and distinct; `s` is an implementation when
/// `external_requirements` lists its name for one of them, else they are returned for its entry.
pub(super) fn member_check(
    st: &mut RunState<'_>,
    s: &OrphanNode,
    external_by_type: &HashMap<String, Vec<String>>,
) -> Result<MemberCheck, StoreError> {
    if !MEMBER_KINDS.contains(&s.kind.as_str()) {
        return Ok(MemberCheck::Unproven(None));
    }
    let types = conforming_types(st, s);
    for t in st.containing.get(&s.id).cloned().unwrap_or_default() {
        if REQUIREMENT_CONTAINER_KINDS.contains(&t.kind.as_str()) && !counted_uses(st, &t).is_empty() {
            return Ok(MemberCheck::Implementation);
        }
    }
    if !types.is_empty() && implements_indexed(st, s, &types)? {
        return Ok(MemberCheck::Implementation);
    }
    let mut refs: Vec<String> =
        types.iter().flat_map(|t| external_by_type.get(&t.id).into_iter().flatten()).map(|r| last_segment(r)).collect();
    refs.sort();
    refs.dedup();
    if refs.is_empty() {
        return Ok(MemberCheck::Unproven(None));
    }
    let listed = refs
        .iter()
        .any(|r| external_requirements(&s.language, r).is_some_and(|names| names.contains(&s.name.as_str())));
    Ok(if listed { MemberCheck::Implementation } else { MemberCheck::Unproven(Some(refs)) })
}

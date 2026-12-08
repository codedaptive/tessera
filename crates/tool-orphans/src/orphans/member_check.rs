//! `member_check`: whether a method or function is an implementation (fork orphans.ts `findOrphans`, the
//! requirement rule, the indexed-conformance check and the external-conformance table), as `implementation_of`
//! judges it. Its result type, `MemberCheck`, is in member_check_kind.rs.

use super::implementation_kind::Implementation;
use super::implementation_of::implementation_of;
use super::member_check_kind::MemberCheck;
use super::run_state::RunState;
use super::OrphanNode;
use std::collections::HashMap;
use store::StoreError;

/// `implementation_of`'s verdict for `s` as the exclusion chain reads it: any rule that held is `Implementation`;
/// `Unproven` keeps the external types found for `s`'s entry.
pub(super) fn member_check(
    st: &mut RunState<'_>,
    s: &OrphanNode,
    external_by_type: &HashMap<String, Vec<String>>,
) -> Result<MemberCheck, StoreError> {
    Ok(match implementation_of(st, s, external_by_type)? {
        Implementation::Unproven(external) => MemberCheck::Unproven(external),
        Implementation::Requirement(_) | Implementation::Indexed | Implementation::External => {
            MemberCheck::Implementation
        }
    })
}

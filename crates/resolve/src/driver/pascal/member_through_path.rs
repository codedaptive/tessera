//! `member_through_path`: the routine a dotted parenless Pascal name reaches.

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::{ResolvedBy, UnresolvedRef};
use ::shared::Node;

use super::{is_data_kind, is_procedural_data, is_routine, member_at_path, PascalMemo, ScopeFound};

/// Confidence of a dotted name's last link, through a unit's name or a receiver's type (pascal-scope.ts:523).
const PATH_CONFIDENCE: f64 = 0.9;

/// The method or function the last link of `path` is declared as (see `member_at_path`); with `holds_routine`, data
/// that holds a routine too (a chain called with its arguments, `Owner.Events.FOnChange(Self)`). Reached through a
/// unit's name it is `import`, else `instance-method`, both 0.9 (the fork's `memberThroughPath`,
/// pascal-scope.ts:519-524).
pub(super) fn member_through_path(
    path: &[&str],
    cls: Option<&Node>,
    r: &UnresolvedRef,
    holds_routine: bool,
    ctx: &dyn ResolutionContext,
    memo: &PascalMemo,
) -> Option<ScopeFound> {
    let last = member_at_path(path, cls, r, ctx, memo)?;
    let holds = holds_routine && is_data_kind(last.node.kind) && is_procedural_data(&last.node, ctx, memo);
    if !is_routine(&last.node) && !holds {
        return None;
    }
    let resolved_by = if last.unit { ResolvedBy::Import } else { ResolvedBy::InstanceMethod };
    Some(ScopeFound { node: last.node, resolved_by, confidence: PATH_CONFIDENCE })
}

//! `ScopeSearch`: the candidates `match_enclosing_scope_member` walks, keyed by the type that declares each.

use std::collections::HashMap;

use super::call_receiver_kind::ReceiverKind;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;

/// One reference's search through the scopes it is written in (fork `name-matcher.ts:14263-14278`): its candidates
/// that are members named exactly the reference's name, indexed once, since a ubiquitous name (`get`, `init`) can
/// bring thousands and the walk asks about several scopes and supertypes.
pub(super) struct ScopeSearch<'a> {
    pub(super) r: &'a UnresolvedRef,
    pub(super) ctx: &'a dyn ResolutionContext,
    pub(super) receiver: ReceiverKind,
    /// By the owner's qualified name (`a::Owner` for `a::Owner::name`).
    pub(super) by_owner: HashMap<&'a str, Vec<&'a Node>>,
    /// By the owner's simple name (`Owner` for `a::Owner::name`).
    pub(super) by_owner_name: HashMap<&'a str, Vec<&'a Node>>,
}

impl<'a> ScopeSearch<'a> {
    /// Indexes the `candidates` whose qualified name is `<owner>::<the reference's name>`, in their order.
    pub(super) fn new(
        r: &'a UnresolvedRef,
        candidates: &[&'a Node],
        ctx: &'a dyn ResolutionContext,
        receiver: ReceiverKind,
    ) -> Self {
        let mut search = ScopeSearch { r, ctx, receiver, by_owner: HashMap::new(), by_owner_name: HashMap::new() };
        for &c in candidates {
            let Some((owner, member)) = c.qualified_name.rsplit_once("::").filter(|(owner, _)| !owner.is_empty())
            else {
                continue;
            };
            if member != r.reference_name {
                continue;
            }
            let simple = owner.rsplit_once("::").map_or(owner, |(_, simple)| simple);
            search.by_owner.entry(owner).or_default().push(c);
            search.by_owner_name.entry(simple).or_default().push(c);
        }
        search
    }
}

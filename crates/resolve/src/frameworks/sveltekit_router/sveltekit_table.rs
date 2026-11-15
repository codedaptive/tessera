//! A project's SvelteKit route table (fork frameworks/sveltekit-router.ts:75-106).

use super::{sveltekit_route_nodes::sveltekit_route_nodes, sveltekit_table_of::sveltekit_table_of};
use crate::frameworks::route_table::RootedRouteTable;
use ::resolve_base::context::ResolutionContext;

/// The `+page.svelte` routes of `ctx`, split by app root. Built afresh on each call; the resolver keeps its own
/// cached copy (`cached_sveltekit_table`).
pub(crate) fn sveltekit_table(ctx: &dyn ResolutionContext) -> RootedRouteTable {
    sveltekit_table_of(&sveltekit_route_nodes(ctx))
}

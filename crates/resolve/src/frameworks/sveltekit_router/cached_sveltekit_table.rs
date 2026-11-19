//! The resolver's SvelteKit route table, rebuilt only when the routes change (fork
//! frameworks/sveltekit-router.ts:75-80).

use super::{
    sveltekit_route_nodes::sveltekit_route_nodes, sveltekit_table_of::sveltekit_table_of, SveltekitRouterFramework,
};
use crate::frameworks::route_table::{cached_table, RootedRouteTable};
use ::resolve_base::context::ResolutionContext;
use ::shared::Node;
use std::sync::MutexGuard;

/// The framework's locked cache through `cached_table`, current for the `+page.svelte` routes of `ctx`.
pub(super) fn cached_sveltekit_table<'f>(
    framework: &'f SveltekitRouterFramework,
    ctx: &dyn ResolutionContext,
) -> MutexGuard<'f, (Vec<Node>, RootedRouteTable)> {
    cached_table(&framework.table_cache, sveltekit_route_nodes(ctx), sveltekit_table_of)
}

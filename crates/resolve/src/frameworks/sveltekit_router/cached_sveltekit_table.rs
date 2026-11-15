//! The resolver's SvelteKit route table, rebuilt only when the routes change (fork
//! frameworks/sveltekit-router.ts:75-80).

use super::{
    sveltekit_route_nodes::sveltekit_route_nodes, sveltekit_table_of::sveltekit_table_of, SveltekitRouterFramework,
};
use crate::frameworks::route_table::RootedRouteTable;
use ::resolve_base::context::ResolutionContext;
use ::shared::Node;
use std::sync::MutexGuard;

/// The locked cache, its table current for `ctx`: the route nodes are read on every call (`ResolutionContext` has no
/// identity to key on) and the table is rebuilt when they differ from the ones it was built from.
pub(super) fn cached_sveltekit_table<'f>(
    framework: &'f SveltekitRouterFramework,
    ctx: &dyn ResolutionContext,
) -> MutexGuard<'f, (Vec<Node>, RootedRouteTable)> {
    let nodes = sveltekit_route_nodes(ctx);
    let mut cache = framework
        .table_cache
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if cache.0 != nodes {
        let table = sveltekit_table_of(&nodes);
        *cache = (nodes, table);
    }
    cache
}

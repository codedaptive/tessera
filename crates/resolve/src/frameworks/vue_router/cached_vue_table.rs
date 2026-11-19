//! `cached_vue_table`: the resolver's Vue route table, rebuilt only when the routes change (fork
//! frameworks/vue-router.ts:251-256).

use super::{
    vue_route_nodes::vue_route_nodes, vue_route_table::VueRouteTable, vue_route_table_of::vue_route_table_of,
    VueRouterFramework,
};
use ::resolve_base::context::ResolutionContext;
use ::shared::Node;
use std::sync::MutexGuard;

/// The locked cache, its table current for `ctx`: the route nodes are read on every call (`ResolutionContext` has no
/// identity to key on) and the table is rebuilt when they differ from the ones it was built from.
pub(super) fn cached_vue_table<'f>(
    framework: &'f VueRouterFramework,
    ctx: &dyn ResolutionContext,
) -> MutexGuard<'f, (Vec<Node>, VueRouteTable)> {
    let nodes = vue_route_nodes(ctx);
    let mut cache = framework.table_cache.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if cache.0 != nodes {
        let table = vue_route_table_of(&nodes, ctx);
        *cache = (nodes, table);
    }
    cache
}

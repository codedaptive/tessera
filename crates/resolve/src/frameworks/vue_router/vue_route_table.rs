//! `VueRouteTable`: the Vue routes by app, by path and by name (fork frameworks/vue-router.ts:224-230).

use crate::frameworks::route_table::RootedRouteTable;
use ::shared::Node;
use std::collections::HashMap;

/// Each app's routes by path (`routes`), and by name per app root (`by_name`), for `router.push({ name: 'login' })`.
/// The first route to claim a name keeps it.
#[derive(Debug, Clone, Default)]
pub(super) struct VueRouteTable {
    pub(super) routes: RootedRouteTable,
    pub(super) by_name: HashMap<String, HashMap<String, Node>>,
}

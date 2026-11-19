//! Vue Router: the routes tables of a file that builds a router (`createRouter`, `createWebHistory`,
//! `createWebHashHistory`, `createMemoryHistory`, `new VueRouter` or `new Router`), holds a `routes: [` or
//! `routes = [` array, imports `vue-router`, or sits in a `router/` or
//! `routes/` path (or is `router.js`, `routes.ts` and the like); a table is a `routes: [` or `routes = [` array or a
//! declaration named for routes or routers (`const constantRoutes = [`, `const tableRouter = {`) (fork
//! vue-router.ts:94-111,136). And the resolver binding those routes to their components and `router.push` /
//! `navigateTo` calls to them (fork frameworks/vue-router.ts). Nuxt's file-convention pages (the fork's `isNuxtPage`,
//! :237-244) are not in the table: no port of `frameworks/vue.ts` emits them.

mod cached_vue_table;
mod component_of;
mod extract_vue_routes;
mod field_string;
mod file_by_suffix;
mod parse_vue_path_object;
mod parse_vue_routes;
mod resolve_vue_navigation;
mod resolve_vue_router;
mod route_component;
mod route_languages;
mod route_name_in_expression;
mod route_walk;
mod route_walk_visit;
mod route_walk_visit_children;
mod vue_component_named;
mod vue_file_language;
mod vue_layout;
mod vue_nav_verb;
mod vue_route_entry;
mod vue_route_id;
mod vue_route_nodes;
mod vue_route_table;
mod vue_route_table_of;
mod vue_router_framework;
pub(crate) use vue_router_framework::VueRouterFramework;
#[cfg(test)]
mod parse_vue_path_object_tests;
#[cfg(test)]
mod parse_vue_routes_tests;
#[cfg(test)]
mod route_name_in_expression_tests;
#[cfg(test)]
mod vue_nav_verb_tests;
#[cfg(test)]
mod vue_router_framework_tests;
#[cfg(test)]
mod cached_vue_table_tests;
#[cfg(test)]
mod component_of_tests;
#[cfg(test)]
mod extract_vue_routes_tests;
#[cfg(test)]
mod field_string_tests;
#[cfg(test)]
mod file_by_suffix_tests;
#[cfg(test)]
mod resolve_vue_navigation_tests;
#[cfg(test)]
mod resolve_vue_router_tests;
#[cfg(test)]
mod route_component_tests;
#[cfg(test)]
mod route_languages_tests;
#[cfg(test)]
mod route_walk_visit_tests;
#[cfg(test)]
mod route_walk_visit_children_tests;
#[cfg(test)]
mod vue_component_named_tests;
#[cfg(test)]
mod vue_file_language_tests;
#[cfg(test)]
mod vue_route_id_tests;
#[cfg(test)]
mod vue_route_nodes_tests;
#[cfg(test)]
mod vue_route_table_of_tests;

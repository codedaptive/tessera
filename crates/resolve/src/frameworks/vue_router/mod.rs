//! Vue Router: routes read from a `createRouter({ routes })` table, and the resolver binding them to their
//! components and `router.push` / `navigateTo` calls to them (fork frameworks/vue-router.ts). Nuxt's file-convention
//! pages (the fork's `isNuxtPage`, :237-244) are not in the table: no port of `frameworks/vue.ts` emits them.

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
#[cfg(test)]
use parse_vue_path_object::parse_vue_path_object;
#[cfg(test)]
use parse_vue_routes::parse_vue_routes;
#[cfg(test)]
use route_name_in_expression::route_name_in_expression;
#[cfg(test)]
use vue_nav_verb::vue_nav_verb;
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

//! SvelteKit navigation: the `+page.svelte` route table and the `goto` / `redirect` resolver
//! (fork frameworks/sveltekit-router.ts).

mod cached_sveltekit_table;
mod nav_languages;
mod resolve_sveltekit_navigation;
mod sveltekit_href_argument;
mod sveltekit_route_nodes;
mod sveltekit_router_framework;
mod sveltekit_table;
mod sveltekit_table_of;
#[cfg(test)]
use sveltekit_href_argument::sveltekit_href_argument;
pub(crate) use sveltekit_router_framework::SveltekitRouterFramework;
pub(crate) use sveltekit_table::sveltekit_table;
#[cfg(test)]
mod cached_sveltekit_table_tests;
#[cfg(test)]
mod nav_languages_tests;
#[cfg(test)]
mod resolve_sveltekit_navigation_tests;
#[cfg(test)]
mod sveltekit_href_argument_tests;
#[cfg(test)]
mod sveltekit_route_nodes_tests;
#[cfg(test)]
mod sveltekit_router_framework_tests;
#[cfg(test)]
mod sveltekit_table_of_tests;
#[cfg(test)]
mod sveltekit_table_tests;
#[cfg(test)]
mod test_support;

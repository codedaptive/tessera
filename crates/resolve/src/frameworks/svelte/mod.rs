//! Svelte and SvelteKit conventions: detection, the `$lib/` import alias, the `$app/` and `$env/` modules, and
//! `+page.svelte` route nodes.

mod detect_svelte;
mod resolve_svelte_lib_alias;
mod resolve_sveltekit_module;
mod svelte_framework;
mod svelte_route_node;
mod svelte_route_path;
pub(super) use svelte_framework::SvelteFramework;
#[cfg(test)]
mod detect_svelte_tests;
#[cfg(test)]
mod resolve_svelte_lib_alias_tests;
#[cfg(test)]
mod svelte_framework_tests;
#[cfg(test)]
mod svelte_route_path_tests;
#[cfg(test)]
mod svelte_route_node_tests;
#[cfg(test)]
mod resolve_sveltekit_module_tests;

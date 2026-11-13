//! Svelte and SvelteKit conventions: detection and the `$lib/` import alias.

mod detect_svelte;
mod resolve_svelte_lib_alias;
mod svelte_framework;
pub(super) use svelte_framework::SvelteFramework;
#[cfg(test)]
mod detect_svelte_tests;
#[cfg(test)]
mod resolve_svelte_lib_alias_tests;
#[cfg(test)]
mod svelte_framework_tests;

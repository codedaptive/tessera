//! Interface overrides from the fork (4fdda779, callback-synthesizer.ts:1740-1921).

mod interface_base_methods;
#[cfg(test)]
mod interface_base_methods_tests;
#[cfg(test)]
mod interface_fixture_tests;
mod interface_method_edges;
#[cfg(test)]
mod interface_method_edges_tests;
mod interface_override_edges;
#[cfg(test)]
mod interface_override_edges_tests;
#[cfg(test)]
mod mod_tests;

pub use interface_override_edges::interface_override_edges;

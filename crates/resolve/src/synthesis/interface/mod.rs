//! Interface overrides from the fork (4fdda779, callback-synthesizer.ts:1626-1921), Go's embedding rules and
//! promoted methods included.

mod go_promoted_edges;
#[cfg(test)]
mod go_promoted_edges_tests;
mod go_promotions;
#[cfg(test)]
mod go_promotions_tests;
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
mod method_key;
#[cfg(test)]
mod mod_tests;

pub use interface_override_edges::interface_override_edges;
use method_key::method_key;

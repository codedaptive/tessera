//! The resolution driver (fork `src/resolution/index.ts`, the core): resolves references in the fork's order and
//! creates the edges.

mod clear_caches;
mod create_edges;
mod edge_metadata;
mod gate_rust_scope;
mod has_any_possible_match;
mod higher_confidence;
mod import_strategy;
mod is_chain_call;
mod is_prerequisite;
mod is_unresolved_js_member_call;
mod match_name;
mod match_rust_scoped_fallback;
mod promote_edge_kind;
mod reference_resolver;
mod reference_resolver_new;
mod reference_resolver_with_imports;
mod resolve_all;
mod resolve_function_ref;
mod resolve_one;
mod unresolved_type_member_edges;
mod via_rust_path;

pub use import_strategy::ImportStrategy;
pub use reference_resolver::ReferenceResolver;

#[cfg(test)]
mod clear_caches_tests;
#[cfg(test)]
mod create_edges_tests;
#[cfg(test)]
mod gate_rust_scope_tests;
#[cfg(test)]
mod has_any_possible_match_tests;
#[cfg(test)]
mod higher_confidence_tests;
#[cfg(test)]
mod is_unresolved_js_member_call_tests;
#[cfg(test)]
mod match_name_tests;
#[cfg(test)]
mod match_rust_scoped_fallback_tests;
#[cfg(test)]
mod resolve_all_tests;
#[cfg(test)]
mod resolve_function_ref_tests;
#[cfg(test)]
mod resolve_member_chain_tests;
#[cfg(test)]
mod resolve_one_qualified_supertype_tests;
#[cfg(test)]
mod resolve_one_scoped_fallback_tests;
#[cfg(test)]
mod resolve_one_tests;
#[cfg(test)]
mod resolve_one_type_parameter_tests;
#[cfg(test)]
mod resolve_one_visibility_tests;
#[cfg(test)]
mod unresolved_type_member_edges_tests;
#[cfg(test)]
mod via_rust_path_tests;

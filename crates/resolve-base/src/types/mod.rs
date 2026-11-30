//! The resolver's types (fork `src/resolution/types.ts`) and the small predicates over them.

mod also_target;
mod code_family;
pub mod crosses_code_boundary;
mod from_reference;
mod import_mapping;
pub mod is_case_insensitive_language;
pub mod is_importable_kind;
pub mod is_inheritance_ref;
pub mod is_supertype_target;
mod language_family;
mod re_export;
mod resolution_result;
mod resolution_stats;
mod resolved_by;
mod resolved_ref;
mod resolved_ref_new;
pub mod same_language_family;
mod same_ranking_language;
mod unresolved_ref;
pub use also_target::AlsoTarget;
pub use crosses_code_boundary::crosses_code_boundary;
pub use import_mapping::ImportMapping;
pub use is_case_insensitive_language::is_case_insensitive_language;
pub use is_importable_kind::is_importable_kind;
pub use is_inheritance_ref::is_inheritance_ref;
pub use is_supertype_target::is_supertype_target;
pub use re_export::ReExport;
pub use resolution_result::ResolutionResult;
pub use resolution_stats::ResolutionStats;
pub use resolved_by::ResolvedBy;
pub use resolved_ref::ResolvedRef;
pub use same_language_family::same_language_family;
pub use same_ranking_language::same_ranking_language;
pub use unresolved_ref::UnresolvedRef;
#[cfg(test)]
mod crosses_code_boundary_tests;
#[cfg(test)]
mod from_reference_tests;
#[cfg(test)]
mod is_case_insensitive_language_tests;
#[cfg(test)]
mod is_importable_kind_tests;
#[cfg(test)]
mod is_inheritance_ref_tests;
#[cfg(test)]
mod is_supertype_target_tests;
#[cfg(test)]
mod resolved_by_tests;
#[cfg(test)]
mod resolved_ref_new_tests;
#[cfg(test)]
mod same_language_family_tests;
#[cfg(test)]
mod same_ranking_language_tests;

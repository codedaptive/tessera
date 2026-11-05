//! Product-shared code: the data model every lane uses (CodeGraph's `src/types.ts`, the part more than one lane
//! needs). Owned by the orchestrator. A lane asks for a type to move here when a second lane needs it; it is never
//! copied between lanes.

#[macro_use]
mod string_enum;

mod checkpoint_wal_only;
mod edge;
mod edge_kind;
mod extraction_error;
mod extraction_result;
mod file_record;
mod gitignore_rules;
mod gitignore_rules_ancestor_ignored;
mod gitignore_rules_from_lines;
mod gitignore_rules_ignores;
mod gitignore_rules_unignores;
mod implicit_record_accessor_doc;
mod index_health;
mod is_generated_file;
mod is_minified_content;
mod is_test_file;
mod is_test_path;
mod iso_utc;
mod js_number_string;
mod language;
mod locale_compare;
mod node;
mod node_kind;
mod posix_basename;
mod program_name;
mod provenance;
mod reference_kind;
mod severity;
mod unresolved_reference;
mod visibility;

pub mod git;
#[cfg(test)]
pub mod test_pids;
#[cfg(test)]
pub mod test_repo;
#[doc(hidden)]
pub mod test_support;

pub use checkpoint_wal_only::checkpoint_wal_only;
pub use edge::Edge;
pub use edge_kind::EdgeKind;
pub use extraction_error::ExtractionError;
pub use extraction_result::ExtractionResult;
pub use file_record::FileRecord;
pub use gitignore_rules::GitignoreRules;
pub use implicit_record_accessor_doc::IMPLICIT_RECORD_ACCESSOR_DOC;
pub use index_health::IndexHealth;
pub use is_generated_file::is_generated_file;
pub use is_minified_content::is_minified_content;
pub use is_test_file::is_test_file;
pub use is_test_path::is_test_path;
pub use iso_utc::iso_utc;
pub use js_number_string::js_number_string;
pub use language::Language;
pub use locale_compare::locale_compare;
pub use node::Node;
pub use node_kind::NodeKind;
pub use posix_basename::posix_basename;
pub use program_name::PROGRAM_NAME;
pub use provenance::Provenance;
pub use reference_kind::ReferenceKind;
pub use severity::Severity;
pub use unresolved_reference::UnresolvedReference;
pub use visibility::Visibility;

#[cfg(test)]
mod checkpoint_wal_only_tests;
#[cfg(test)]
mod edge_kind_tests;
#[cfg(test)]
mod edge_tests;
#[cfg(test)]
mod extraction_error_tests;
#[cfg(test)]
mod extraction_result_tests;
#[cfg(test)]
mod file_record_tests;
#[cfg(test)]
mod gitignore_rules_ancestor_ignored_tests;
#[cfg(test)]
mod gitignore_rules_from_lines_tests;
#[cfg(test)]
mod gitignore_rules_ignores_tests;
#[cfg(test)]
mod gitignore_rules_tests;
#[cfg(test)]
mod gitignore_rules_unignores_tests;
#[cfg(test)]
mod index_health_tests;
#[cfg(test)]
mod is_generated_file_tests;
#[cfg(test)]
mod is_minified_content_tests;
#[cfg(test)]
mod is_test_file_tests;
#[cfg(test)]
mod is_test_path_tests;
#[cfg(test)]
mod iso_utc_tests;
#[cfg(test)]
mod js_number_string_tests;
#[cfg(test)]
mod language_tests;
#[cfg(test)]
mod locale_compare_tests;
#[cfg(test)]
mod node_kind_tests;
#[cfg(test)]
mod node_tests;
#[cfg(test)]
mod posix_basename_tests;
#[cfg(test)]
mod program_name_tests;
#[cfg(test)]
mod provenance_tests;
#[cfg(test)]
mod reference_kind_tests;
#[cfg(test)]
mod severity_tests;
#[cfg(test)]
mod string_enum_tests;
#[cfg(test)]
mod unresolved_reference_tests;
#[cfg(test)]
mod visibility_tests;

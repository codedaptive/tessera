//! Go package, package-clause and type lookup, what the Go target-kind gate reads from a reference's line and scope,
//! and the Go qualifier visibility check.

mod find_go_module_for_import;
mod find_go_package_member;
mod go_dir_of;
mod go_dot_imported_supertype;
mod go_dot_imports;
mod go_file_imports;
mod go_import;
mod go_import_package_dir;
mod go_memo;
mod go_memo_clear;
mod go_memo_package_clause;
mod go_module;
mod go_module_package_dir;
mod go_package_dir;
mod go_package_types;
mod go_packages;
mod go_packages_bare_type_dir;
mod go_packages_dot_imports;
mod go_packages_imports;
mod go_packages_lines;
mod go_packages_modules;
mod go_packages_nearest_module;
mod go_packages_package_dir;
mod go_qualification;
mod go_ref_line;
mod go_ref_local_decl;
mod go_ref_qualification;
mod go_spells_bare;
mod go_type_position_target;
mod go_written_qualifier;
mod is_go_bare_name;
mod is_go_external_qualified;
mod is_go_ident;
mod is_go_ident_byte;
mod is_go_locally_bound;
mod is_go_outside_import;
mod is_go_qualifier_visible;
mod is_go_type_kind;
mod is_go_unknown_qualified;
mod is_in_go_qualifier_package;
mod match_go_asserted_call;
mod match_go_chained_call;
mod match_go_indexed_call;
pub(crate) mod scope;
pub(crate) mod syntax;
pub(crate) mod types;
pub(crate) mod value;

pub(super) use find_go_module_for_import::find_go_module_for_import;
pub(crate) use find_go_package_member::find_go_package_member;
pub(super) use go_dot_imported_supertype::go_dot_imported_supertype;
pub(super) use go_file_imports::go_file_imports;
pub(super) use go_import::GoImport;
pub(crate) use go_import_package_dir::go_import_package_dir;
pub use go_memo::GoMemo;
pub(super) use go_module::GoModule;
pub(super) use go_module_package_dir::go_module_package_dir;
pub(crate) use go_package_dir::go_package_dir;
pub(crate) use go_package_types::go_package_types;
pub(super) use go_packages::GoPackages;
pub(crate) use go_ref_qualification::go_ref_qualification;
pub(super) use go_type_position_target::go_type_position_target;
pub(super) use is_go_bare_name::is_go_bare_name;
pub(super) use is_go_locally_bound::is_go_locally_bound;
pub(super) use is_go_qualifier_visible::is_go_qualifier_visible;
pub(super) use is_go_type_kind::is_go_type_kind;
pub(super) use is_go_unknown_qualified::is_go_unknown_qualified;
use go_dir_of::go_dir_of;
use go_dot_imports::GoDotImports;
use go_qualification::GoQualification;
use go_ref_line::go_ref_line;
pub(crate) use go_ref_local_decl::go_ref_local_decl;
use go_spells_bare::go_spells_bare;
use go_written_qualifier::go_written_qualifier;
use is_go_external_qualified::is_go_external_qualified;
use is_go_ident::is_go_ident;
use is_go_ident_byte::is_go_ident_byte;
use is_go_outside_import::is_go_outside_import;
use is_in_go_qualifier_package::is_in_go_qualifier_package;
pub(super) use match_go_asserted_call::match_go_asserted_call;
pub(super) use match_go_chained_call::match_go_chained_call;
pub(super) use match_go_indexed_call::match_go_indexed_call;

#[cfg(test)]
mod find_go_module_for_import_tests;
#[cfg(test)]
mod find_go_package_member_tests;
#[cfg(test)]
mod go_dir_of_tests;
#[cfg(test)]
mod go_dot_imported_supertype_tests;
#[cfg(test)]
mod go_file_imports_tests;
#[cfg(test)]
mod go_import_package_dir_tests;
#[cfg(test)]
mod go_memo_clear_tests;
#[cfg(test)]
mod go_memo_package_clause_tests;
#[cfg(test)]
mod go_memo_tests;
#[cfg(test)]
mod go_module_package_dir_tests;
#[cfg(test)]
mod go_package_dir_tests;
#[cfg(test)]
mod go_package_types_tests;
#[cfg(test)]
mod go_packages_bare_type_dir_tests;
#[cfg(test)]
mod go_packages_dot_imports_tests;
#[cfg(test)]
mod go_packages_imports_tests;
#[cfg(test)]
mod go_packages_lines_tests;
#[cfg(test)]
mod go_packages_modules_tests;
#[cfg(test)]
mod go_packages_nearest_module_tests;
#[cfg(test)]
mod go_packages_package_dir_tests;
#[cfg(test)]
mod go_ref_line_tests;
#[cfg(test)]
mod go_ref_local_decl_tests;
#[cfg(test)]
mod go_ref_qualification_tests;
#[cfg(test)]
mod go_spells_bare_tests;
#[cfg(test)]
mod go_type_position_target_tests;
#[cfg(test)]
mod go_written_qualifier_tests;
#[cfg(test)]
mod is_go_bare_name_tests;
#[cfg(test)]
mod is_go_external_qualified_tests;
#[cfg(test)]
mod is_go_ident_tests;
#[cfg(test)]
mod is_go_ident_byte_tests;
#[cfg(test)]
mod is_go_locally_bound_tests;
#[cfg(test)]
mod is_go_outside_import_tests;
#[cfg(test)]
mod is_go_qualifier_visible_tests;
#[cfg(test)]
mod is_go_type_kind_tests;
#[cfg(test)]
mod is_go_unknown_qualified_tests;
#[cfg(test)]
mod is_in_go_qualifier_package_tests;
#[cfg(test)]
mod match_go_asserted_call_tests;
#[cfg(test)]
mod match_go_chained_call_tests;
#[cfg(test)]
mod match_go_indexed_call_tests;

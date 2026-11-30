//! Go type facts read from the index: which package declares a type, its aliases and embeddings, and a method on it.

mod go_alias_target;
mod go_decl_lines;
mod go_declared_type_package;
mod go_embedded_types;
mod go_has_no_project_methods;
mod go_method_on_type;
mod go_named_type_decls;
mod go_type_ref;
mod go_type_text;
mod go_unread_file_declares;
mod go_unread_file_methods;
mod go_unread_package_files;
mod go_written_type;
mod is_go_builtin_field_type;
mod is_go_outside_package;
mod is_go_stdlib_package;
mod is_go_outside_type;

pub(crate) use go_alias_target::go_alias_target;
use go_decl_lines::go_decl_lines;
pub(crate) use go_declared_type_package::go_declared_type_package;
pub(crate) use go_embedded_types::go_embedded_types;
pub(crate) use go_has_no_project_methods::go_has_no_project_methods;
pub(crate) use go_method_on_type::go_method_on_type;
pub(crate) use go_named_type_decls::go_named_type_decls;
pub(crate) use go_type_ref::GoTypeRef;
pub(crate) use go_type_text::GoTypeText;
pub(crate) use go_unread_file_declares::go_unread_file_declares;
pub(crate) use go_unread_file_methods::go_unread_file_methods;
pub(crate) use go_unread_package_files::go_unread_package_files;
pub(crate) use go_written_type::go_written_type;
pub(crate) use is_go_builtin_field_type::is_go_builtin_field_type;
pub(crate) use is_go_outside_package::is_go_outside_package;
pub(crate) use is_go_outside_type::is_go_outside_type;
pub(crate) use is_go_stdlib_package::is_go_stdlib_package;

#[cfg(test)]
mod go_alias_target_tests;
#[cfg(test)]
mod go_decl_lines_tests;
#[cfg(test)]
mod go_declared_type_package_tests;
#[cfg(test)]
mod go_embedded_types_tests;
#[cfg(test)]
mod go_has_no_project_methods_tests;
#[cfg(test)]
mod go_method_on_type_tests;
#[cfg(test)]
mod go_named_type_decls_tests;
#[cfg(test)]
mod go_types_fixture;
#[cfg(test)]
mod go_unread_file_declares_tests;
#[cfg(test)]
mod go_unread_file_methods_tests;
#[cfg(test)]
mod go_unread_package_files_tests;
#[cfg(test)]
mod go_written_type_tests;
#[cfg(test)]
mod is_go_builtin_field_type_tests;
#[cfg(test)]
mod is_go_outside_package_tests;
#[cfg(test)]
mod is_go_outside_type_tests;

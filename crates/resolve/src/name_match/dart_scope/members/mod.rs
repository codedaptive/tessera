//! The members a Dart chain link's typed reading reaches (fork `name-matcher.ts` at 4fdda779): a type's lineage, its
//! instance and static members, getters and setters, declared return types, and the names a library or a scope
//! brings in; the getter a member read runs (`match_dart_member_read`), whether a method is another library's
//! unnamed extension member (`is_foreign_unnamed_dart_extension_member`), and the `extension` a class node stands for
//! (`dart_extension_decl`), which the fuzzy matcher reads to refuse unnamed extensions.

mod accessor_tails;
mod dart_enclosing_type;
mod dart_extension_decl;
mod dart_extension_owner_of;
mod dart_function_named;
mod dart_library_files;
mod dart_library_pick;
mod dart_lineage;
mod dart_member_of;
mod dart_prefixed_decls;
mod dart_return_type;
mod dart_static_member;
mod dart_universal_rank;
mod is_dart_getter;
mod is_dart_name_hidden;
mod is_dart_setter;
mod is_dart_static_member;
mod is_foreign_unnamed_dart_extension_member;
mod is_qualified_member;
mod lineage;
mod match_dart_member_read;
mod match_dart_prefixed_call;
mod nearest_to_call;
pub(super) use dart_enclosing_type::dart_enclosing_type;
pub(crate) use dart_extension_decl::dart_extension_decl;
#[cfg(test)]
use dart_extension_owner_of::dart_extension_owner_of;
pub(super) use dart_function_named::dart_function_named;
#[cfg(test)]
use dart_library_files::dart_library_files;
pub(super) use dart_library_pick::dart_library_pick;
pub(super) use dart_lineage::dart_lineage;
pub(super) use dart_member_of::dart_member_of;
pub(super) use dart_prefixed_decls::dart_prefixed_decls;
pub(super) use dart_return_type::dart_return_type;
pub(super) use dart_static_member::dart_static_member;
pub(super) use is_dart_getter::is_dart_getter;
pub(super) use is_dart_name_hidden::is_dart_name_hidden;
pub(super) use is_dart_setter::is_dart_setter;
#[cfg(test)]
use is_dart_static_member::is_dart_static_member;
pub(crate) use is_foreign_unnamed_dart_extension_member::is_foreign_unnamed_dart_extension_member;
pub(super) use lineage::DartLineage;
pub(crate) use match_dart_member_read::match_dart_member_read;
pub(super) use match_dart_prefixed_call::match_dart_prefixed_call;

#[cfg(test)]
mod dart_enclosing_type_tests;
#[cfg(test)]
mod dart_extension_decl_tests;
#[cfg(test)]
mod dart_extension_owner_of_tests;
#[cfg(test)]
mod dart_function_named_tests;
#[cfg(test)]
mod dart_library_files_tests;
#[cfg(test)]
mod dart_library_pick_tests;
#[cfg(test)]
mod dart_lineage_tests;
#[cfg(test)]
mod dart_member_of_tests;
#[cfg(test)]
mod dart_prefixed_decls_tests;
#[cfg(test)]
mod dart_return_type_tests;
#[cfg(test)]
mod dart_static_member_tests;
#[cfg(test)]
mod is_dart_getter_tests;
#[cfg(test)]
mod is_dart_name_hidden_tests;
#[cfg(test)]
mod is_dart_setter_tests;
#[cfg(test)]
mod is_dart_static_member_tests;
#[cfg(test)]
mod is_foreign_unnamed_dart_extension_member_tests;
#[cfg(test)]
mod match_dart_member_read_tests;
#[cfg(test)]
mod match_dart_prefixed_call_tests;

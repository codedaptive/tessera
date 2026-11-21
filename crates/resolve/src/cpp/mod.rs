//! C and C++ declared types (fork `src/resolution/cpp-supertypes.ts`, `isCppDeclaredTypeRef` and the declared path of
//! `matchCppDeclaredType`/`lookUpCppClass`): the type a member of a C or C++ class or an alias is declared with, found
//! by C++ name lookup from the holder's scope among the declarations its translation unit can see: the scopes around
//! it with class bases, qualified names, the `using`s and namespace aliases before it, the global scope. Every such
//! reference is answered here, a type or no edge; none goes on to ordinary routing. The fork steps not ported give no
//! edge where the fork may link: an alias in the middle of a qualified name, the namespace a macro opens, the sole
//! type found by its qualified tail for a name of several segments (in C), the rename-first lookup through macro
//! renames and the includer step (`match_cpp_declared_type` says where each applies).

mod c_macro_header_renames;
mod c_macro_rename_memo;
mod c_macro_rename_memo_clear;
mod c_macro_rename_memo_may_rename;
mod collect_template_header;
mod cpp_base_clause;
mod cpp_base_memo;
mod cpp_base_memo_bases;
mod cpp_base_memo_clear;
mod cpp_class_named;
mod cpp_declared;
mod cpp_declared_name_refused;
mod cpp_declared_named;
mod cpp_lookup;
mod cpp_namespace_aliases;
mod cpp_parent_scope;
mod cpp_scopes_within;
mod cpp_template_memo;
mod cpp_template_memo_clear;
mod cpp_template_memo_parameters;
mod cpp_type_named;
mod cpp_type_segments;
mod cpp_using;
mod cpp_using_kind;
mod cpp_using_lookup;
mod cpp_using_memo;
mod cpp_using_memo_clear;
mod cpp_using_memo_namespace_aliases;
mod cpp_using_memo_usings;
mod cpp_usings_in;
mod declaration_node;
mod declared_in;
mod index_c_macro_renames;
mod is_c_header_file;
mod is_cpp_class;
mod is_cpp_declared_type_ref;
mod is_cpp_identifier;
mod is_cpp_type;
mod lookup_segments;
mod match_cpp_declared_type;
mod member_of;
mod pick;
mod seen_from;
mod sole_c_tail;
mod split_cpp_top_level;
mod strip_cpp_template_arguments;
mod template_parameters_around;
mod type_declarations;
pub(crate) use c_macro_rename_memo::CMacroRenameMemo;
pub(crate) use cpp_base_memo::CppBaseMemo;
pub(crate) use cpp_template_memo::CppTemplateMemo;
pub(crate) use cpp_using_memo::CppUsingMemo;
pub(crate) use is_cpp_declared_type_ref::is_cpp_declared_type_ref;
pub(crate) use match_cpp_declared_type::match_cpp_declared_type;
#[cfg(test)]
mod c_macro_header_renames_tests;
#[cfg(test)]
mod c_macro_rename_memo_tests;
#[cfg(test)]
mod c_macro_rename_memo_clear_tests;
#[cfg(test)]
mod c_macro_rename_memo_may_rename_tests;
#[cfg(test)]
mod collect_template_header_tests;
#[cfg(test)]
mod cpp_declared_name_refused_tests;
#[cfg(test)]
mod cpp_declared_named_tests;
#[cfg(test)]
mod cpp_parent_scope_tests;
#[cfg(test)]
mod cpp_scopes_within_tests;
#[cfg(test)]
mod cpp_template_memo_tests;
#[cfg(test)]
mod cpp_template_memo_clear_tests;
#[cfg(test)]
mod cpp_template_memo_parameters_tests;
#[cfg(test)]
mod cpp_using_memo_tests;
#[cfg(test)]
mod cpp_using_memo_clear_tests;
#[cfg(test)]
mod declaration_node_tests;
#[cfg(test)]
mod index_c_macro_renames_tests;
#[cfg(test)]
mod is_c_header_file_tests;
#[cfg(test)]
mod is_cpp_declared_type_ref_tests;
#[cfg(test)]
mod is_cpp_identifier_tests;
#[cfg(test)]
mod is_cpp_type_tests;
#[cfg(test)]
mod match_cpp_declared_type_tests;
#[cfg(test)]
mod pick_tests;
#[cfg(test)]
mod seen_from_tests;
#[cfg(test)]
mod sole_c_tail_tests;
#[cfg(test)]
mod split_cpp_top_level_tests;
#[cfg(test)]
mod strip_cpp_template_arguments_tests;
#[cfg(test)]
mod template_parameters_around_tests;

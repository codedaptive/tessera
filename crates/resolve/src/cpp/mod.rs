//! C and C++ declared types (fork `src/resolution/cpp-supertypes.ts`, `isCppDeclaredTypeRef` and the declared path of
//! `matchCppDeclaredType`/`lookUpCppClass`): the type a member of a C or C++ class or an alias is declared with, found
//! by C++ name lookup from the holder's scope among the declarations its translation unit can see. Every such
//! reference is answered here, a type or no edge; none goes on to ordinary routing. The fork steps not ported give no
//! edge where the fork may link: qualified lookup, the rename-first lookup through macro renames, the includer step,
//! base members and `using` lookups (`match_cpp_declared_type` says where each applies).

mod c_macro_header_renames;
mod c_macro_rename_memo;
mod c_macro_rename_memo_clear;
mod c_macro_rename_memo_may_rename;
mod collect_template_header;
mod cpp_declared_name_refused;
mod cpp_declared_named;
mod cpp_enclosing_lookup;
mod cpp_parent_scope;
mod cpp_scopes_within;
mod cpp_template_memo;
mod cpp_template_memo_clear;
mod cpp_template_memo_parameters;
mod cpp_using_memo;
mod cpp_using_memo_clear;
mod cpp_using_memo_using_lines;
mod declaration_node;
mod has_prior_using;
mod index_c_macro_renames;
mod is_c_header_file;
mod is_cpp_declared_type_ref;
mod is_cpp_identifier;
mod is_cpp_type;
mod match_cpp_declared_type;
mod pick;
mod scope_has_bases;
mod seen_from;
mod sole_c_tail;
mod split_cpp_top_level;
mod strip_cpp_template_arguments;
mod template_parameters_around;
mod using_lines;
pub(crate) use c_macro_rename_memo::CMacroRenameMemo;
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
mod cpp_enclosing_lookup_tests;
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
mod cpp_using_memo_using_lines_tests;
#[cfg(test)]
mod declaration_node_tests;
#[cfg(test)]
mod has_prior_using_tests;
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
mod scope_has_bases_tests;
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
#[cfg(test)]
mod using_lines_tests;

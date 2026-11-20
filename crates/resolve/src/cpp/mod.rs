//! C and C++ declared types (fork `src/resolution/cpp-supertypes.ts`, `isCppDeclaredTypeRef` and the declared path of
//! `matchCppDeclaredType`/`lookUpCppClass`): the type a member of a C or C++ class or an alias is declared with, found
//! by C++ name lookup from the holder's scope among the declarations its translation unit can see. A lookup that finds
//! nothing is no edge; one whose answer depends on a step not ported here (a class scope's bases, an earlier `using`,
//! a type only an including file could define) is left undecided.

mod cpp_declared_named;
mod cpp_parent_scope;
mod cpp_scopes_within;
mod cpp_using_memo;
mod cpp_using_memo_clear;
mod declaration_node;
mod has_prior_using;
mod includer_may_define;
mod is_cpp_declared_type_ref;
mod is_cpp_type;
mod match_cpp_declared_type;
mod pick;
mod scope_has_bases;
mod seen_from;
mod sole_c_tail;
mod using_lines;
pub(crate) use cpp_using_memo::CppUsingMemo;
pub(crate) use is_cpp_declared_type_ref::is_cpp_declared_type_ref;
pub(crate) use match_cpp_declared_type::match_cpp_declared_type;
#[cfg(test)]
mod cpp_declared_named_tests;
#[cfg(test)]
mod cpp_parent_scope_tests;
#[cfg(test)]
mod cpp_scopes_within_tests;
#[cfg(test)]
mod cpp_using_memo_clear_tests;
#[cfg(test)]
mod cpp_using_memo_tests;
#[cfg(test)]
mod declaration_node_tests;
#[cfg(test)]
mod has_prior_using_tests;
#[cfg(test)]
mod includer_may_define_tests;
#[cfg(test)]
mod is_cpp_declared_type_ref_tests;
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
mod using_lines_tests;

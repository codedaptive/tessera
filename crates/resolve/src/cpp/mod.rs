//! C and C++ declared types (fork `src/resolution/cpp-supertypes.ts`, `isCppDeclaredTypeRef` and the declared path of
//! `matchCppDeclaredType`/`lookUpCppClass`): the type a member of a C or C++ class or an alias is declared with, found
//! by C++ name lookup from the holder's scope among the declarations its translation unit can see.

mod cpp_declared_named;
mod cpp_parent_scope;
mod cpp_scopes_within;
mod declaration_node;
mod has_prior_using;
mod is_cpp_declared_type_ref;
mod is_cpp_type;
mod match_cpp_declared_type;
mod pick;
mod seen_from;
mod sole_c_tail;
pub(crate) use is_cpp_declared_type_ref::is_cpp_declared_type_ref;
pub(crate) use match_cpp_declared_type::match_cpp_declared_type;
#[cfg(test)]
mod cpp_scopes_within_tests;
#[cfg(test)]
mod declaration_node_tests;
#[cfg(test)]
mod has_prior_using_tests;
#[cfg(test)]
mod pick_tests;
#[cfg(test)]
mod seen_from_tests;

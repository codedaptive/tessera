//! The PHP type model (fork `name-matcher.ts:9174-9460`): a file's namespace and imports, the qualified name a class
//! name refers to, a type's supertypes and ancestry read from source, the method a type has or reaches (its own, an
//! ancestor's, a facade's target's), and the checks the exact-name and receiver steps make with them: how a
//! `$this`/`self`/`parent` call was written and whether a method is in its scope, whether a receiver's name reaches a
//! method, and the Eloquent model a local holds; and the PHP receiver step (`php_receiver`, fork `matchMethodCall`): a
//! `$this->prop->method()` call through the property's type, a dotted call through its receiver's declared type, then
//! the receiver-name guesses.

mod is_php_method_in_scope;
mod is_php_type_kind;
mod php_ancestor_method;
mod php_ancestry;
mod php_ancestry_type;
mod php_facade_method;
mod php_file_names_class;
mod php_file_scope;
mod php_file_scope_type;
mod php_model_factory_local_type;
mod php_own_method;
mod php_receiver;
mod php_receiver_guesses;
mod php_receiver_reaches;
mod php_self_receiver;
mod php_self_via;
mod php_supertype_qns;
mod php_this_property_call;
mod php_type_method;
mod php_type_qn;
mod php_typed_receiver;
mod php_unnamed_class_method;
pub(crate) use is_php_method_in_scope::is_php_method_in_scope;
pub(crate) use php_ancestor_method::php_ancestor_method;
pub(crate) use php_facade_method::php_facade_method;
pub(crate) use php_file_names_class::php_file_names_class;
pub(crate) use php_receiver::php_receiver;
pub(crate) use php_receiver_reaches::php_receiver_reaches;
pub(crate) use php_self_receiver::php_self_receiver;
pub(crate) use php_unnamed_class_method::php_unnamed_class_method;
#[cfg(test)]
mod php_fixture;
#[cfg(test)]
mod is_php_method_in_scope_tests;
#[cfg(test)]
mod is_php_type_kind_tests;
#[cfg(test)]
mod php_ancestor_method_tests;
#[cfg(test)]
mod php_ancestry_tests;
#[cfg(test)]
mod php_facade_method_tests;
#[cfg(test)]
mod php_file_names_class_tests;
#[cfg(test)]
mod php_file_scope_tests;
#[cfg(test)]
mod php_model_factory_local_type_tests;
#[cfg(test)]
mod php_own_method_tests;
#[cfg(test)]
mod php_receiver_guesses_tests;
#[cfg(test)]
mod php_receiver_tests;
#[cfg(test)]
mod php_receiver_reaches_tests;
#[cfg(test)]
mod php_self_receiver_tests;
#[cfg(test)]
mod php_supertype_qns_tests;
#[cfg(test)]
mod php_this_property_call_tests;
#[cfg(test)]
mod php_type_method_tests;
#[cfg(test)]
mod php_type_qn_tests;
#[cfg(test)]
mod php_typed_receiver_tests;
#[cfg(test)]
mod php_unnamed_class_method_tests;

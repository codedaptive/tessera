//! The member a call names in the class it is written in (fork `matchEnclosingScopeMember`,
//! `name-matcher.ts:14199-14481`), read from how the call names its receiver (`call_receiver_kind`), and the TS/JS
//! `super` call sites that step leaves alone (`is_js_super_call_site`, fork `js-super-calls.ts:36-43`), which
//! `crate::js`'s super-call step also reads, as it reads `word_positions`.

mod call_receiver_kind;
mod callable_first;
mod declares_supertype;
mod direct_supertypes;
mod header_of;
mod is_js_super_call_site;
mod is_member_owner_kind;
mod match_enclosing_scope_member;
mod receiver_kind;
mod scope_search;
mod scope_search_in_scope;
mod scope_search_inherited_by_name;
mod scope_search_inherited_through;
mod scope_search_new;
mod word_positions;
pub(crate) use is_js_super_call_site::is_js_super_call_site;
pub(crate) use match_enclosing_scope_member::match_enclosing_scope_member;
pub(crate) use word_positions::word_positions;
#[cfg(test)]
mod call_receiver_kind_tests;
#[cfg(test)]
mod callable_first_tests;
#[cfg(test)]
mod declares_supertype_tests;
#[cfg(test)]
mod direct_supertypes_tests;
#[cfg(test)]
mod header_of_tests;
#[cfg(test)]
mod is_js_super_call_site_tests;
#[cfg(test)]
mod is_member_owner_kind_tests;
#[cfg(test)]
mod match_enclosing_scope_member_tests;
#[cfg(test)]
mod scope_search_in_scope_tests;
#[cfg(test)]
mod scope_search_inherited_by_name_tests;
#[cfg(test)]
mod scope_search_inherited_through_tests;
#[cfg(test)]
mod scope_search_new_tests;
#[cfg(test)]
mod word_positions_tests;

//! TS/JS `super.name(…)` calls (fork `js-super-calls.ts`): whether a call is written on `super`
//! (`is_js_super_call_site`), the method of the class's parent such a call runs (`match_js_super_call`), and the
//! languages whose `super` calls are read that way (`is_js_super_call_language`).

mod class_member_around;
mod extends_clause;
mod inherited_method;
mod is_js_super_call_language;
mod is_js_super_call_site;
mod js_words;
mod match_js_super_call;
mod own_method;
mod superclasses_of;
mod writes_class_before;
pub(crate) use is_js_super_call_site::is_js_super_call_site;
pub(crate) use match_js_super_call::match_js_super_call;
#[cfg(test)]
mod class_member_around_tests;
#[cfg(test)]
mod extends_clause_tests;
#[cfg(test)]
mod inherited_method_tests;
#[cfg(test)]
mod is_js_super_call_language_tests;
#[cfg(test)]
mod is_js_super_call_site_tests;
#[cfg(test)]
mod js_words_tests;
#[cfg(test)]
mod match_js_super_call_tests;
#[cfg(test)]
mod own_method_tests;
#[cfg(test)]
mod superclasses_of_tests;
#[cfg(test)]
mod writes_class_before_tests;

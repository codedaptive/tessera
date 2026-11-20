//! JavaScript-family helpers shared by the driver and the name matcher: which languages are the JS family, the
//! fork's `[\w$]` word character, the runtime's built-in names and calls, whether a name is one of the calling file's
//! imports, and TS/JS `super.name(…)` calls (`super_calls`): whether a call is written on `super` and the method it
//! runs.

pub(crate) mod builtins;
mod is_import_binding;
mod is_js_family;
mod is_js_word_char;
mod super_calls;
pub(crate) use is_import_binding::is_import_binding;
pub(crate) use is_js_family::is_js_family;
pub(crate) use is_js_word_char::is_js_word_char;
pub(crate) use super_calls::is_js_super_call_site;
pub(crate) use super_calls::match_js_super_call;
#[cfg(test)]
mod is_import_binding_tests;
#[cfg(test)]
mod is_js_family_tests;
#[cfg(test)]
mod is_js_word_char_tests;

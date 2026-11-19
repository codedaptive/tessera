//! The JS runtime's built-in names: its globals, the library calls the driver drops, and React's hooks.

mod is_js_built_in_dropped_call;
mod is_react_hook;
mod js_built_ins;
pub(crate) use is_js_built_in_dropped_call::is_js_built_in_dropped_call;
pub(crate) use is_react_hook::is_react_hook;
pub(crate) use js_built_ins::JS_BUILT_INS;
#[cfg(test)]
mod is_js_built_in_dropped_call_tests;
#[cfg(test)]
mod is_react_hook_tests;

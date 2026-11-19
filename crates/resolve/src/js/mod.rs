//! JavaScript-family helpers shared by the driver and the name matcher: which languages are the JS family, the
//! runtime's built-in names and calls, and whether a name is one of the calling file's imports.

pub(crate) mod builtins;
mod is_import_binding;
mod is_js_family;
pub(crate) use is_import_binding::is_import_binding;
pub(crate) use is_js_family::is_js_family;
#[cfg(test)]
mod is_import_binding_tests;
#[cfg(test)]
mod is_js_family_tests;

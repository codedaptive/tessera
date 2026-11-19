//! JavaScript-family helpers shared by the driver and the name matcher: the runtime's built-in names and calls, and
//! whether a name is one of the calling file's imports.

pub(crate) mod builtins;
mod is_import_binding;
pub(crate) use is_import_binding::is_import_binding;
#[cfg(test)]
mod is_import_binding_tests;

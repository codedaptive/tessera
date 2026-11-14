//! TypeScript's and TSX's walker mappings and hooks, from languages/typescript.ts at 4fdda779, and the class
//! member, import and modifier helpers the JavaScript walker shares with them.

mod callable_field_value;
mod classify_ts_class_member;
mod extract_tsjs_import;
mod has_async_child;
mod has_export_ancestor;
mod has_static_modifier;
mod is_ambient_export;
mod is_ambient_function_signature;
mod is_const_declaration;
mod resolve_field_body;
mod typescript_extractor;
mod typescript_hooks;
mod typescript_language;
mod typescript_metadata;

pub(crate) use classify_ts_class_member::classify_ts_class_member;
pub(crate) use extract_tsjs_import::extract_tsjs_import;
pub(crate) use has_async_child::has_async_child;
pub(crate) use has_export_ancestor::has_export_ancestor;
pub(crate) use has_static_modifier::has_static_modifier;
pub(crate) use is_const_declaration::is_const_declaration;
pub(crate) use resolve_field_body::resolve_field_body;
pub use typescript_extractor::TypeScriptExtractor;

#[cfg(test)]
pub(crate) mod parse_tsjs;
#[cfg(test)]
mod callable_field_value_tests;
#[cfg(test)]
mod classify_ts_class_member_tests;
#[cfg(test)]
mod extract_tsjs_import_tests;
#[cfg(test)]
mod has_async_child_tests;
#[cfg(test)]
mod has_export_ancestor_tests;
#[cfg(test)]
mod has_static_modifier_tests;
#[cfg(test)]
mod is_ambient_export_tests;
#[cfg(test)]
mod is_ambient_function_signature_tests;
#[cfg(test)]
mod is_const_declaration_tests;
#[cfg(test)]
mod resolve_field_body_tests;
#[cfg(test)]
mod typescript_extractor_tests;
#[cfg(test)]
mod typescript_hooks_tests;
#[cfg(test)]
mod typescript_language_tests;
#[cfg(test)]
mod typescript_metadata_tests;

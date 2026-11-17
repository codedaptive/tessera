//! Objective-C declaration and message hooks for the shared native tree-sitter walker (the fork's
//! `src/extraction/languages/objc.ts`, and the `message_expression` branch of `tree-sitter.ts` `extractCall`).

mod extract_message_call;
mod objc_extractor;
mod objc_hooks;
mod objc_language;
mod objc_message_selector;
mod objc_metadata;
mod objc_method_name;
mod objc_property_name;
mod objc_resolve_body;
mod objc_return_type;
mod visit_class_implementation;
use objc_message_selector::objc_message_selector;
pub use objc_extractor::ObjcExtractor;
#[cfg(test)]
mod extract_message_call_tests;
#[cfg(test)]
mod objc_hooks_tests;
#[cfg(test)]
mod objc_language_tests;
#[cfg(test)]
mod objc_message_selector_tests;
#[cfg(test)]
mod objc_metadata_tests;
#[cfg(test)]
mod objc_method_name_tests;
#[cfg(test)]
mod objc_property_name_tests;
#[cfg(test)]
mod objc_resolve_body_tests;
#[cfg(test)]
mod objc_return_type_tests;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod visit_class_implementation_tests;

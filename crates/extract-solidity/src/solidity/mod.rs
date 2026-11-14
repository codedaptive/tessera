//! Solidity declaration, naming, metadata and import hooks for the shared native tree-sitter walker.

mod fallback_receive_name;
mod handle_container;
mod handle_member_declaration;
mod handle_struct_or_enum;
mod inheritance_ancestors;
mod js_trimmed;
mod solidity_extractor;
mod solidity_hooks;
mod solidity_import;
mod solidity_language;
mod solidity_metadata;
mod solidity_signature;
use fallback_receive_name::fallback_receive_name;
use handle_container::handle_container;
use handle_member_declaration::handle_member_declaration;
use handle_struct_or_enum::handle_struct_or_enum;
use inheritance_ancestors::inheritance_ancestors;
use js_trimmed::js_trimmed;
pub use solidity_extractor::SolidityExtractor;
use solidity_import::solidity_import;
use solidity_signature::solidity_signature;
#[cfg(test)]
mod fallback_receive_name_tests;
#[cfg(test)]
mod handle_container_tests;
#[cfg(test)]
mod handle_member_declaration_tests;
#[cfg(test)]
mod handle_struct_or_enum_tests;
#[cfg(test)]
mod inheritance_ancestors_tests;
#[cfg(test)]
mod js_trimmed_tests;
#[cfg(test)]
mod parse_comparison_tests;
#[cfg(test)]
mod solidity_hooks_tests;
#[cfg(test)]
mod solidity_import_tests;
#[cfg(test)]
mod solidity_language_tests;
#[cfg(test)]
mod solidity_metadata_tests;
#[cfg(test)]
mod solidity_signature_tests;
#[cfg(test)]
mod test_support;

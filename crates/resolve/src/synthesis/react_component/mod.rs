//! React component reading for JSX render synthesis: what a file exports, declares, wraps or loads lazily as a
//! component (4fdda779 frameworks/react.ts:474-907, 1484-1931).
//!
//! Past 150 lines only by the `#[cfg(test)]` declarations of its sibling test files (charter rule 5); the bridge
//! itself is under 70.

mod bind_pattern;
mod binding_property;
mod block_value;
mod conditional_loader;
mod declaration_text;
mod declared_component;
mod declared_component_type;
mod declared_value;
mod default_exported_name;
mod exported_component;
mod exported_component_in;
mod exported_local;
mod function_parts;
mod function_parts_type;
mod handed_component;
mod held_binding;
mod identifier_len;
mod import_mappings_of;
mod initializer_at;
mod is_component_kind;
mod is_exported_component_kind;
mod is_identifier;
mod is_pascal_case;
mod js_regex;
mod js_trim;
mod lazy_module_file;
mod lazy_route_component;
mod lazy_value_modules;
mod loaded;
mod loaded_page;
mod loaded_page_type;
mod loader_of;
mod loader_value;
mod match_bracket;
mod max_reexport_hops;
mod member_of;
mod object_entries;
mod object_entries_type;
mod own_export;
mod picked_export;
mod re_exports_of;
mod scope_id;
mod scopes;
mod scopes_bind;
mod scopes_name_value;
mod scopes_open;
mod script_language;
mod skip_string;
mod statement_end;
mod top_level_items;
mod value_loader;
mod value_of;
mod without_default;
mod wrapped_component;
mod wrapped_component_name;
mod wrapped_name;

pub use declared_component::declared_component;
pub use declared_component_type::DeclaredComponent;
pub use exported_component::exported_component;
pub use lazy_value_modules::lazy_value_modules;
pub use wrapped_component_name::wrapped_component_name;
pub(crate) use import_mappings_of::import_mappings_of;

#[cfg(test)]
mod bind_pattern_tests;
#[cfg(test)]
mod binding_property_tests;
#[cfg(test)]
mod block_value_tests;
#[cfg(test)]
mod conditional_loader_tests;
#[cfg(test)]
mod declaration_text_tests;
#[cfg(test)]
mod declared_component_tests;
#[cfg(test)]
mod declared_value_tests;
#[cfg(test)]
mod default_exported_name_tests;
#[cfg(test)]
mod exported_component_in_tests;
#[cfg(test)]
mod exported_component_tests;
#[cfg(test)]
mod exported_local_tests;
#[cfg(test)]
mod function_parts_tests;
#[cfg(test)]
mod handed_component_tests;
#[cfg(test)]
mod held_binding_tests;
#[cfg(test)]
mod identifier_len_tests;
#[cfg(test)]
mod import_mappings_of_tests;
#[cfg(test)]
mod initializer_at_tests;
#[cfg(test)]
mod is_component_kind_tests;
#[cfg(test)]
mod is_exported_component_kind_tests;
#[cfg(test)]
mod is_identifier_tests;
#[cfg(test)]
mod is_pascal_case_tests;
#[cfg(test)]
mod js_regex_tests;
#[cfg(test)]
mod js_trim_tests;
#[cfg(test)]
mod lazy_module_file_tests;
#[cfg(test)]
mod lazy_route_component_tests;
#[cfg(test)]
mod lazy_value_modules_tests;
#[cfg(test)]
mod loaded_page_tests;
#[cfg(test)]
mod loader_of_tests;
#[cfg(test)]
mod loader_value_tests;
#[cfg(test)]
mod match_bracket_tests;
#[cfg(test)]
mod member_of_tests;
#[cfg(test)]
mod object_entries_tests;
#[cfg(test)]
mod own_export_tests;
#[cfg(test)]
mod picked_export_tests;
#[cfg(test)]
mod re_exports_of_tests;
#[cfg(test)]
mod scopes_bind_tests;
#[cfg(test)]
mod scopes_name_value_tests;
#[cfg(test)]
mod scopes_open_tests;
#[cfg(test)]
mod script_language_tests;
#[cfg(test)]
mod skip_string_tests;
#[cfg(test)]
mod statement_end_tests;
#[cfg(test)]
mod top_level_items_tests;
#[cfg(test)]
mod value_loader_tests;
#[cfg(test)]
mod value_of_tests;
#[cfg(test)]
mod without_default_tests;
#[cfg(test)]
mod wrapped_component_name_tests;
#[cfg(test)]
mod wrapped_component_tests;
#[cfg(test)]
mod wrapped_name_tests;

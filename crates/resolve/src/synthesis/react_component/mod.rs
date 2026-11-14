//! React component reading for JSX render synthesis: what a file exports, declares, wraps or loads lazily as a
//! component (4fdda779 frameworks/react.ts:473-914, 1484-1932).

mod bind_pattern;
mod binding_property;
mod block_value;
mod component_kinds;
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
mod handed_component;
mod held_binding;
mod import_mappings_of;
mod initializer_at;
mod is_identifier;
mod js_regex;
mod js_trim;
mod lazy_module_file;
mod lazy_route_component;
mod lazy_value_modules;
mod loaded;
mod loaded_page;
mod loader_of;
mod loader_value;
mod match_bracket;
mod member_of;
mod object_entries;
mod own_export;
mod picked_export;
mod re_exports_of;
mod script_language;
mod skip_string;
mod statement_end;
mod top_level_items;
mod value_loader;
mod value_of;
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
mod declared_component_tests;
#[cfg(test)]
mod exported_component_tests;
#[cfg(test)]
mod wrapped_component_name_tests;
#[cfg(test)]
mod lazy_value_modules_tests;

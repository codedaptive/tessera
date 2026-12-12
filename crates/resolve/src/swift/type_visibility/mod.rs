//! Where a Swift reference to a type may land (fork `swift-type-visibility.ts`): on the type's own declaration, never an
//! extension; a nested type only where it can be named bare; a qualified inheritance entry on the type its path names;
//! and a static call, or a call through a type path, on the type's own member (or one its project supertypes supply),
//! or a `references` edge to the type when the member is external.

mod bare_scope_depth;
mod blank_string_literals;
mod chain;
mod chain_key;
mod declaration_for;
mod declared_in;
mod declared_supertypes;
mod declares_extension;
mod declares_member;
mod extended_path;
mod extensions_only;
mod fits_path;
mod gate_swift_type_target;
mod generic_args;
mod head_text;
mod imported_modules;
mod inherited_type_names;
mod is_exported_import;
mod is_path;
mod is_reducer_enum;
mod is_swift_extension;
mod is_swift_type_call;
mod is_swift_type_member_call;
mod is_swift_type_path_call;
mod is_type_kind;
mod lines_of;
mod member_type_path;
mod module_identity_of;
mod module_qualified;
mod names_a_type;
mod nearest_overrides;
mod of_declaration;
mod owner_path;
mod parent_path;
mod pick_declaration;
mod re_exports;
mod re_exports_of;
mod resolve_swift_qualified_supertype;
mod resolve_swift_type_call;
mod resolve_swift_type_path_call;
mod scored;
mod seen_modules;
mod static_call_visible;
mod swift_extended_conformances;
mod swift_memo;
mod swift_memo_clear;
mod swift_supertype_chain;
mod swift_types;
mod swift_type_qualified_call_edges;
mod swift_unresolved_type_member_edges;
mod type_nodes_at;
mod type_path;
mod written_name;
mod written_owner_path;
mod written_path;
pub use declares_extension::declares_extension;
pub use gate_swift_type_target::gate_swift_type_target;
pub use is_swift_type_call::is_swift_type_call;
pub use is_swift_type_path_call::is_swift_type_path_call;
pub use resolve_swift_qualified_supertype::resolve_swift_qualified_supertype;
pub use resolve_swift_type_call::resolve_swift_type_call;
pub use resolve_swift_type_path_call::resolve_swift_type_path_call;
pub use swift_extended_conformances::swift_extended_conformances;
pub use swift_memo::SwiftMemo;
pub use swift_type_qualified_call_edges::swift_type_qualified_call_edges;
pub use swift_unresolved_type_member_edges::swift_unresolved_type_member_edges;
#[cfg(test)]
mod bare_scope_depth_tests;
#[cfg(test)]
mod blank_string_literals_tests;
#[cfg(test)]
mod chain_key_tests;
#[cfg(test)]
mod declaration_for_tests;
#[cfg(test)]
mod declared_in_tests;
#[cfg(test)]
mod declared_supertypes_tests;
#[cfg(test)]
mod declares_extension_tests;
#[cfg(test)]
mod declares_member_tests;
#[cfg(test)]
mod extended_path_tests;
#[cfg(test)]
mod extensions_only_tests;
#[cfg(test)]
mod fits_path_tests;
#[cfg(test)]
mod gate_swift_type_target_tests;
#[cfg(test)]
mod generic_args_tests;
#[cfg(test)]
mod head_text_tests;
#[cfg(test)]
mod imported_modules_tests;
#[cfg(test)]
mod inherited_type_names_tests;
#[cfg(test)]
mod is_exported_import_tests;
#[cfg(test)]
mod is_path_tests;
#[cfg(test)]
mod is_reducer_enum_tests;
#[cfg(test)]
mod is_swift_extension_tests;
#[cfg(test)]
mod is_swift_type_call_tests;
#[cfg(test)]
mod is_swift_type_member_call_tests;
#[cfg(test)]
mod is_swift_type_path_call_tests;
#[cfg(test)]
mod is_type_kind_tests;
#[cfg(test)]
mod lines_of_tests;
#[cfg(test)]
mod member_type_path_tests;
#[cfg(test)]
mod module_identity_of_tests;
#[cfg(test)]
mod module_qualified_tests;
#[cfg(test)]
mod names_a_type_tests;
#[cfg(test)]
mod nearest_overrides_tests;
#[cfg(test)]
mod of_declaration_tests;
#[cfg(test)]
mod owner_path_tests;
#[cfg(test)]
mod parent_path_tests;
#[cfg(test)]
mod pick_declaration_tests;
#[cfg(test)]
mod re_exports_of_tests;
#[cfg(test)]
mod resolve_swift_qualified_supertype_tests;
#[cfg(test)]
mod resolve_swift_type_call_tests;
#[cfg(test)]
mod resolve_swift_type_path_call_tests;
#[cfg(test)]
mod seen_modules_tests;
#[cfg(test)]
mod static_call_visible_tests;
#[cfg(test)]
mod swift_extended_conformances_tests;
#[cfg(test)]
mod swift_memo_clear_tests;
#[cfg(test)]
mod swift_supertype_chain_tests;
#[cfg(test)]
mod swift_type_qualified_call_edges_tests;
#[cfg(test)]
mod swift_unresolved_type_member_edges_tests;
#[cfg(test)]
mod type_nodes_at_tests;
#[cfg(test)]
mod type_path_tests;
#[cfg(test)]
mod written_name_tests;
#[cfg(test)]
mod written_owner_path_tests;
#[cfg(test)]
mod written_path_tests;

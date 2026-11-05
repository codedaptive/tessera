//! The declaration ladder, namespaces, enum bodies and the naming helpers shared by the declaration handlers.

mod class_expression_head;
mod class_expression_languages;
mod dispatch_declaration;
mod dispatch_type_declaration;
mod dispatch_variable;
mod extract_enum_members;
mod extract_react_component_node;
mod extract_swift_member_property;
mod is_cpp_constructor_declaration;
mod is_styled_tag;
mod open_cpp_body_scope;
mod react_component_hoc;
mod react_component_hocs;
mod swift_property_info;
mod visit_in_cpp_brace_scope;
mod visit_named_children;
mod visit_namespace;
mod walk_enum_body;

pub(crate) use class_expression_head::class_expression_head;
pub(crate) use class_expression_languages::CLASS_EXPRESSION_LANGUAGES;
pub(crate) use swift_property_info::swift_property_info;
pub(crate) use is_cpp_constructor_declaration::is_cpp_constructor_declaration;
pub(crate) use is_styled_tag::is_styled_tag;
pub(crate) use react_component_hoc::react_component_hoc;
pub(crate) use react_component_hocs::REACT_COMPONENT_HOCS;

#[cfg(test)]
mod class_expression_head_tests;
#[cfg(test)]
mod class_expression_languages_tests;
#[cfg(test)]
mod dispatch_declaration_tests;
#[cfg(test)]
mod dispatch_type_declaration_tests;
#[cfg(test)]
mod dispatch_variable_tests;
#[cfg(test)]
mod extract_enum_members_tests;
#[cfg(test)]
mod extract_react_component_node_tests;
#[cfg(test)]
mod extract_swift_member_property_tests;
#[cfg(test)]
mod is_cpp_constructor_declaration_tests;
#[cfg(test)]
mod is_styled_tag_tests;
#[cfg(test)]
mod open_cpp_body_scope_tests;
#[cfg(test)]
mod react_component_hoc_tests;
#[cfg(test)]
mod react_component_hocs_tests;
#[cfg(test)]
mod swift_property_info_tests;
#[cfg(test)]
mod visit_in_cpp_brace_scope_tests;
#[cfg(test)]
mod visit_named_children_tests;
#[cfg(test)]
mod visit_namespace_tests;
#[cfg(test)]
mod walk_enum_body_tests;

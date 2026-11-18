//! The types a declarator names past the type written before it: a function pointer's parameters
//! (c-cpp.ts `collectDeclaratorTypeNames` at 4fdda779).

use super::c_type_name::CTypeName;
use super::collect_c_type_names::collect_c_type_names;
use super::inner_declarator::inner_declarator;
use ::tree_sitter::Node;
use std::collections::HashSet;
use crate::tree_sitter::WalkSource;

pub(super) fn collect_declarator_type_names<'t>(
    declarator: Node<'t>,
    own: &HashSet<String>,
    source: &WalkSource<'_>,
    names: &mut Vec<CTypeName<'t>>,
) {
    stack_guard!();
    if declarator.kind() == "function_declarator" {
        if let Some(parameters) = declarator.child_by_field_name("parameters") {
            collect_c_type_names(parameters, own, source, names);
        }
    }
    if !declarator.kind().ends_with("declarator") {
        return;
    }
    if let Some(inner) = inner_declarator(declarator) {
        collect_declarator_type_names(inner, own, source, names);
    }
}

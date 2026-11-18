//! The type names a C or C++ alias is declared with: `redisObject` in `typedef struct redisObject robj;`, `Foo` in
//! `using Foos = std::vector<Foo>;` (c-cpp.ts `cAliasTypeNames` at 4fdda779). The alias's own name is skipped, so
//! `typedef struct dict dict;` names no other type.

use super::c_type_name::CTypeName;
use super::collect_c_type_names::collect_c_type_names;
use super::collect_declarator_type_names::collect_declarator_type_names;
use ::tree_sitter::Node;
use std::collections::HashSet;
use crate::tree_sitter::WalkSource;

pub(crate) fn c_alias_type_names<'t>(alias: Node<'t>, own_name: &str, source: &WalkSource<'_>) -> Vec<CTypeName<'t>> {
    let mut names = Vec::new();
    let own = HashSet::from([own_name.to_string()]);
    if let Some(ty) = alias.child_by_field_name("type") {
        collect_c_type_names(ty, &own, source, &mut names);
    }
    for declarator in alias.children_by_field_name("declarator", &mut alias.walk()) {
        collect_declarator_type_names(declarator, &own, source, &mut names);
    }
    names
}

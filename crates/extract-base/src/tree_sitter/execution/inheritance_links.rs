//! The supertype links one child of a declaration writes (f2b04c92 tree-sitter.ts extractInheritance 7797-8170).

use super::{extends_clause_links, go_embedded_type_name, strip_cpp_template_args, supertype_name};
use ::shared::EdgeKind;
use ::shared::Language;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// `(name, kind, position)` for each supertype `child` names, under a declaration of kind `parent_kind`. Container
/// children (`field_declaration_list`, `class_heritage`) are recursed into by the caller.
pub(crate) fn inheritance_links<'tree>(
    parent_kind: &str,
    child: Node<'tree>,
    source: &WalkSource<'_>,
    language: Language,
) -> Vec<(String, EdgeKind, Node<'tree>)> {
    let text = |n: Node| source.node_text(n).to_string();
    let named = named_children(child);
    let extends = |n: Node<'tree>| (text(n), EdgeKind::Extends, n);
    match child.kind() {
        // Dart `class A = B with M implements I;` keeps its supertypes in a `mixin_application`.
        "mixin_application_class" if language == Language::Dart => named
            .iter()
            .filter(|c| c.kind() == "mixin_application")
            .flat_map(|application| named_children(*application))
            .flat_map(|t| match t.kind() {
                "type_identifier" => vec![extends(t)],
                "mixins" => named_children(t)
                    .into_iter()
                    .filter(|m| m.kind() == "type_identifier")
                    .map(|m| (text(m), EdgeKind::Implements, m))
                    .collect(),
                "interfaces" => named_children(t)
                    .into_iter()
                    .map(|i| (text(i), EdgeKind::Implements, i))
                    .collect(),
                _ => Vec::new(),
            })
            .collect(),
        "extends_clause" | "superclass" | "base_clause" | "extends_interfaces" => {
            extends_clause_links(child, source, language)
        }
        // TS `interface Repo<T> extends Base, ns.Shape, Store<T>`: a generic supertype by its `name` field.
        "extends_type_clause" => {
            let mut cursor = child.walk();
            let targets: Vec<Node> = child.children_by_field_name("type", &mut cursor).collect();
            targets
                .into_iter()
                .map(|t| {
                    let named = (t.kind() == "generic_type")
                        .then(|| t.child_by_field_name("name"))
                        .flatten();
                    (text(named.unwrap_or(t)), EdgeKind::Extends, t)
                })
                .collect()
        }
        // C++ `: public Base, private ns::Tpl<int>`: access specifiers skipped, template arguments dropped (#1043).
        "base_class_clause" => named
            .into_iter()
            .filter(|t| {
                matches!(
                    t.kind(),
                    "type_identifier" | "qualified_identifier" | "template_type"
                )
            })
            .map(|t| (strip_cpp_template_args(&text(t)), EdgeKind::Extends, t))
            .collect(),
        "implements_clause" | "class_interface_clause" | "super_interfaces" | "interfaces" => {
            let targets = match named.iter().find(|c| c.kind() == "type_list") {
                Some(list) => named_children(*list),
                None => named,
            };
            targets
                .into_iter()
                .map(|t| (supertype_name(t, source), EdgeKind::Implements, t))
                .collect()
        }
        // Python `class Flask(Scaffold, Mixin):`; a keyword argument is no base.
        "argument_list" if parent_kind == "class_definition" => named
            .into_iter()
            .filter(|a| matches!(a.kind(), "identifier" | "attribute"))
            .map(extends)
            .collect(),
        // Go interface embedding: a type_elem of one named type; a union, `~T` or basic type is a type set.
        "type_elem" if language == Language::Go => {
            let terms: Vec<Node> = named
                .into_iter()
                .filter(|c| c.kind() != "comment")
                .collect();
            let embedded =
                (terms.len() == 1).then(|| go_embedded_type_name(terms.first().copied(), source));
            embedded.flatten().into_iter().map(extends).collect()
        }
        // Go struct embedding: a field_declaration with no field name.
        "field_declaration" if language == Language::Go => {
            let named_field = named.iter().any(|c| c.kind() == "field_identifier");
            let embedded = (!named_field)
                .then(|| go_embedded_type_name(child.child_by_field_name("type"), source));
            embedded.flatten().into_iter().map(extends).collect()
        }
        "trait_bounds" => named
            .into_iter()
            .filter_map(rust_trait_bound)
            .map(extends)
            .collect(),
        // C# `class Movie : BaseItem, IPlugin`: base class and interfaces alike, a generic base by its identifier.
        "base_list" => named
            .into_iter()
            .map(|base| {
                let identifier = (base.kind() == "generic_name")
                    .then(|| first_of(base, "identifier"))
                    .flatten();
                (text(identifier.unwrap_or(base)), EdgeKind::Extends, base)
            })
            .collect(),
        "delegation_specifier" => kotlin_delegation(&named).into_iter().map(extends).collect(),
        // Swift `: Kit.Runner<Int>`: the dotted path of the user_type's segments, without arguments.
        "inheritance_specifier" => named
            .into_iter()
            .filter(|c| c.kind() == "user_type")
            .take(1)
            .filter_map(|user_type| {
                let segments: Vec<String> = named_children(user_type)
                    .into_iter()
                    .filter(|s| s.kind() == "type_identifier")
                    .map(text)
                    .collect();
                (!segments.is_empty()).then(|| (segments.join("."), EdgeKind::Extends, user_type))
            })
            .collect(),
        "identifier" | "type_identifier" if parent_kind == "class_heritage" => vec![extends(child)],
        _ => Vec::new(),
    }
}

fn named_children(node: Node) -> Vec<Node> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor).collect()
}

fn first_of<'tree>(node: Node<'tree>, kind: &str) -> Option<Node<'tree>> {
    named_children(node).into_iter().find(|c| c.kind() == kind)
}

/// A Rust supertrait bound's trait name node: `Super`, `Deserialize<'de>`, `for<'de> Deserialize<'de>`. A lifetime
/// bound names no trait.
fn rust_trait_bound(bound: Node) -> Option<Node> {
    match bound.kind() {
        "type_identifier" => Some(bound),
        "generic_type" => first_of(bound, "type_identifier"),
        "higher_ranked_trait_bound" => first_of(bound, "generic_type")
            .and_then(|generic| first_of(generic, "type_identifier"))
            .or_else(|| first_of(bound, "type_identifier")),
        _ => None,
    }
}

/// Kotlin `: Bar`, `: Bar()` and `: a.Qux`: the first type identifier of the user type, or of the constructor
/// invocation's user type. A `by` delegation names neither and links nothing.
fn kotlin_delegation<'tree>(named: &[Node<'tree>]) -> Option<Node<'tree>> {
    if let Some(user_type) = named.iter().find(|c| c.kind() == "user_type") {
        return Some(first_of(*user_type, "type_identifier").unwrap_or(*user_type));
    }
    let invocation = named
        .iter()
        .find(|c| c.kind() == "constructor_invocation")?;
    let user_type = first_of(*invocation, "user_type");
    Some(
        user_type
            .and_then(|u| first_of(u, "type_identifier"))
            .or(user_type)
            .unwrap_or(*invocation),
    )
}

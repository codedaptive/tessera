//! extractDartReturnType, fork 4fdda779 languages/dart.ts:395-415.

use super::dart_child::dart_child;
use super::dart_ctor_info::dart_ctor_info;
use super::dart_inner_signature::dart_inner_signature;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// The declared return type as a bare type name, for chained static-factory and fluent calls (#750): the first
/// `type_identifier` of the signature, which for `List<Foo>` is the container (its arguments are a sibling), and
/// for `p.Bar` its last segment. A constructor returns its class. A name that is not `[A-Za-z_][A-Za-z0-9_]*`
/// gives None. A `type_identifier` holds no type arguments, so the fork's `<…>` strip has nothing to remove here.
pub(super) fn dart_return_type(node: Node, source: &WalkSource<'_>) -> Option<String> {
    if let Some((class_name, _)) = dart_ctor_info(node, *source) {
        return Some(class_name.to_string());
    }
    let written = source.node_text(dart_child(dart_inner_signature(node), "type_identifier")?).trim();
    let last = written.rsplit('.').next()?;
    let mut chars = last.chars();
    let head = chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_');
    (head && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')).then(|| last.to_string())
}

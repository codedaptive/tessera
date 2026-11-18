//! dartCtorInfo, fork 4fdda779 languages/dart.ts:369-393.

use super::dart_constructor_signature::dart_constructor_signature;
use super::dart_enclosing_type_name::dart_enclosing_type_name;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// `(class name, constructor name)` for a constructor `node`: `<Class>.<name>` is a named constructor, a bare
/// `<Class>` the unnamed one (named as its class). tree-sitter-dart misparses `@override (T) m()` as a
/// one-identifier constructor, so a signature whose first identifier is not the enclosing type's name is the
/// method it is, and gives None. Only the identifiers before the parameters count: a redirecting factory names
/// its target after them (`factory Foo() = _Impl.named;`).
pub(super) fn dart_ctor_info<'s>(node: Node, source: WalkSource<'s>) -> Option<(&'s str, &'s str)> {
    let ctor = dart_constructor_signature(node)?;
    let ids: Vec<&str> = ctor
        .named_children(&mut ctor.walk())
        .take_while(|c| c.kind() != "formal_parameter_list")
        .filter(|c| c.kind() == "identifier")
        .map(|c| source.node_text(c))
        .collect();
    let class_name = dart_enclosing_type_name(node, source)?;
    if *ids.first()? != class_name {
        return None;
    }
    Some((class_name, ids.get(1).copied().unwrap_or(class_name)))
}

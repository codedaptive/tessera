//! `is_cpp_class`: whether a node is a C or C++ class, struct or union.

use ::shared::{Language, Node, NodeKind};

/// Whether `n` is a C or C++ class, struct or union (fork `isCFamily` and `CLASS_KINDS`, cpp-type-aliases.ts:33).
pub(super) fn is_cpp_class(n: &Node) -> bool {
    matches!(n.language, Language::C | Language::Cpp)
        && matches!(n.kind, NodeKind::Class | NodeKind::Struct | NodeKind::Union)
}

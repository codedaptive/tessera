//! Recognizes TS/JS object literals with static function members (f2b04c92 #2300); callers apply the file gate.

use super::{is_owned_object_kind, owned_member};
use crate::shared::Language;
use ::tree_sitter::Node;

pub(crate) fn owned_object(node: Node, language: Language) -> Option<Node> {
    if !matches!(
        language,
        Language::Typescript
            | Language::Tsx
            | Language::Javascript
            | Language::Jsx
            | Language::Arkts
    ) || !is_owned_object_kind(node.kind())
    {
        return None;
    }
    (0..node.named_child_count())
        .filter_map(|i| node.named_child(i))
        .any(|n| owned_member(n).is_some())
        .then_some(node)
}

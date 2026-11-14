//! `is_dart_type_value`: is a node a value a Dart type holds?

use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// Fork `VALUE_KINDS` (`name-matcher.ts:32375`).
const VALUE_KINDS: [NodeKind; 4] = [NodeKind::Variable, NodeKind::Constant, NodeKind::Field, NodeKind::Property];

/// Whether `n` is a value a Dart type holds (fork `isDartTypeValue`, `name-matcher.ts:5185-5187`): an enum constant,
/// a `static const` / `final`, owned by a type. A bare name reaches one only from inside the type, like its methods.
pub(crate) fn is_dart_type_value(n: &Node) -> bool {
    n.language == Language::Dart
        && (n.kind == NodeKind::EnumMember || VALUE_KINDS.contains(&n.kind))
        && n.qualified_name.contains("::")
}

//! `is_csharp_type_kind`: the fork's `CSHARP_TYPE_KINDS`.

use ::shared::NodeKind;

/// Fork `CSHARP_TYPE_KINDS` (`name-matcher.ts:7926`): class, interface, enum, struct, record. The C# extractor emits a
/// `record` as a class and a `record struct` as a struct (`kernel/src/csharp.rs`), so no record kind is listed.
pub(super) fn is_csharp_type_kind(kind: NodeKind) -> bool {
    matches!(kind, NodeKind::Class | NodeKind::Interface | NodeKind::Enum | NodeKind::Struct)
}

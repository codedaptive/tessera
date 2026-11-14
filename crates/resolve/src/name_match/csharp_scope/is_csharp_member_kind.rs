//! `is_csharp_member_kind`: the fork's `CSHARP_MEMBER_KINDS`.

use ::shared::NodeKind;

/// Fork `CSHARP_MEMBER_KINDS` (`name-matcher.ts:7927`): method, property, field, enum_member, constant, event. There
/// is no event kind and the C# extractor emits no event node, so the other five are listed.
pub(super) fn is_csharp_member_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Method | NodeKind::Property | NodeKind::Field | NodeKind::EnumMember | NodeKind::Constant
    )
}

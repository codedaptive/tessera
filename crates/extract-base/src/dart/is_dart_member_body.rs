//! DART_MEMBER_BODIES, fork 4fdda779 languages/dart.ts:122-123.

/// The bodies a Dart field `declaration` can sit in: a class's or mixin's, an extension's, an enum's.
pub(super) fn is_dart_member_body(kind: &str) -> bool {
    matches!(kind, "class_body" | "extension_body" | "enum_body")
}

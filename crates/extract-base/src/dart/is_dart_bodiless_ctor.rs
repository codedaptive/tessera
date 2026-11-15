//! DART_BODILESS_CTORS, fork 4fdda779 languages/dart.ts:322-330.

/// `const Foo.bar();` and a redirecting factory `const factory Foo.bar() = _Bar;` never have a body and each
/// parse as a signature kind of its own.
pub(super) fn is_dart_bodiless_ctor(kind: &str) -> bool {
    matches!(kind, "constant_constructor_signature" | "redirecting_factory_constructor_signature")
}

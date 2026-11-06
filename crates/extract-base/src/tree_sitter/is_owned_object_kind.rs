//! The object-literal syntax kinds whose members the walker treats as an object's own (f2b04c92
//! tree-sitter.ts:2777, 3372): only `object` and `object_expression`.

pub(crate) fn is_owned_object_kind(kind: &str) -> bool {
    matches!(kind, "object" | "object_expression")
}

//! `not_in_record_fields`: the fork's `NOT_IN_RECORD_FIELDS` (pascal-preparse.ts:95-98).

/// Whether the lowercased `word` is one an anonymous record's fields can't hold, so a `record` before it is something
/// else.
pub(crate) fn not_in_record_fields(word: &str) -> bool {
    matches!(
        word,
        "begin"
            | "class"
            | "object"
            | "interface"
            | "implementation"
            | "procedure"
            | "function"
            | "constructor"
            | "destructor"
            | "property"
            | "type"
            | "var"
            | "const"
            | "private"
            | "protected"
            | "public"
            | "published"
            | "strict"
    )
}

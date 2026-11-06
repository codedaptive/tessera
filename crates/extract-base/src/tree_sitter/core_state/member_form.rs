//! The three dispatcher branches that create a data member (f2b04c92 tree-sitter.ts:1721-1806).

/// Kept apart so a method-classified property never picks up C# accessor-body handling.
pub(crate) enum MemberForm {
    MethodClassifiedProperty,
    PropertyDeclaration,
    FieldDeclaration,
}

//! An unnamed member of another class-like type (`struct S { union { … } u; };`), whose names are the holder's
//! (c-cpp.ts `isUnnamedMemberType` at 4fdda779).

use ::tree_sitter::Node;

pub(crate) fn is_unnamed_member_type(specifier: Node) -> bool {
    specifier.child_by_field_name("name").is_none()
        && specifier.parent().is_some_and(|parent| parent.kind() == "field_declaration")
}

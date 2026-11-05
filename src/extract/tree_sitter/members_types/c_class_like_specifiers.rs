//! C and C++ specifiers that define a class-like type, or an enum, when they carry a body (c-cpp.ts:47 at 4fdda779;
//! C has no `class_specifier`).

pub(crate) const C_CLASS_LIKE_SPECIFIERS: [&str; 4] =
    ["class_specifier", "struct_specifier", "union_specifier", "enum_specifier"];

//! `is_js_path_specifier`: a module specifier written as a path.

/// A specifier written as a path: relative (`./x`, `../x`, `.`, `..`), rooted, or an alias with a folder in it (`@/lib/x`,
/// `~/x`, `$lib/x`), or a scoped package (`@excalidraw/common`), which no binding can be named and which a `tsconfig`
/// path or a workspace member can map to a project file. Not an imported binding's name or a bare package (`react`).
pub fn is_js_path_specifier(name: &str) -> bool {
    name.starts_with("./")
        || name.starts_with("../")
        || name == "."
        || name == ".."
        || (name.contains('/') && !name.chars().any(char::is_whitespace))
}

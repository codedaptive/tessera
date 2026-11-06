//! `is_js_family_file`: a `.js`, `.ts`, `.jsx`, `.tsx`, `.mjs`, `.cjs`, `.mts` or `.cts` file.

/// Whether the path ends in a JavaScript or TypeScript source extension (fork `JS_FAMILY_FILE`, `\.(?:[cm]?[jt]sx?)$`).
pub fn is_js_family_file(path: &str) -> bool {
    let Some((_, ext)) = path.rsplit_once('.') else {
        return false;
    };
    let ext = ext.strip_prefix(['c', 'm']).unwrap_or(ext);
    matches!(ext, "js" | "ts" | "jsx" | "tsx")
}

//! `extract_import_mappings`: the names a file imports.

use super::extract_js_imports::extract_js_imports;
use super::extract_python_imports::extract_python_imports;
use crate::types::ImportMapping;
use ::shared::Language;

/// The import mappings of a file. The ES-module family reads ES imports and `require`s from the file; Svelte, Vue and
/// Astro single-file components import through plain ES6 in their script block (the import scan is safe over the
/// whole file, markup and styles included, because it only matches `import ... from '...'`). Python reads its
/// `from X import` and module-level `import` statements (`extract_python_imports`). Every other language returns
/// none until its resolver is ported.
pub fn extract_import_mappings(
    _file_path: &str,
    content: &str,
    language: Language,
) -> Vec<ImportMapping> {
    use ::shared::language::Language::*;
    match language {
        Typescript | Javascript | Tsx | Jsx | Arkts | Svelte | Vue | Astro => {
            extract_js_imports(content)
        }
        Python => extract_python_imports(content),
        _ => Vec::new(),
    }
}

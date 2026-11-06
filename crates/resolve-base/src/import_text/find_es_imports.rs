//! `find_es_imports`: every ES import statement in a text.

use super::es_import::EsImport;
use super::match_es_import::match_es_import;

/// The `import ... from '...'` statements of `content`, left to right and not overlapping (a match is followed by a
/// search from its end).
pub(super) fn find_es_imports(content: &str) -> Vec<EsImport> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(offset) = content[from..].find("import") {
        let at = from + offset;
        match match_es_import(content, at) {
            Some(found) => {
                from = found.end;
                out.push(found);
            }
            None => from = at + "import".len(),
        }
    }
    out
}

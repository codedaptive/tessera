//! The fork's `isBareScriptCfml` (cfml-extractor.ts).

/// Whether CFML `source` is bare-script (`component { … }`, the modern style) rather than tag-based
/// (`<cfcomponent>`, `<cfif>`, HTML): the first real token, after a UTF-8 BOM (endemic in CFML's Windows-editor
/// history), whitespace, and `//` and `/* */` comments, is not `<`. An empty or whitespace-only source counts as
/// script; either way it yields no symbols, only the file node.
pub fn is_bare_script_cfml(source: &str) -> bool {
    let mut rest = source;
    loop {
        rest = rest.trim_start_matches([' ', '\t', '\n', '\r', '\u{feff}']);
        if let Some(comment) = rest.strip_prefix("//") {
            rest = comment.split_once('\n').map_or("", |(_, after)| after);
        } else if let Some(comment) = rest.strip_prefix("/*") {
            rest = comment.split_once("*/").map_or("", |(_, after)| after);
        } else {
            return !rest.starts_with('<');
        }
    }
}

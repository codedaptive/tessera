//! The substitutions the normaliser uses for one side's answers.
use std::fs;
use std::path::Path;

use crate::known_mappings::known_mappings;
use crate::output_text_strips::output_text_strips;
use crate::read_known_differences::read_known_differences;
use crate::read_substitutions::read_substitutions;

/// The run's path substitutions (`subst_text`, read_substitutions's format), and for side `tessera` after them the
/// known-differences spellings the normaliser maps (known_mappings, from crates/tessera/tests/parity/known-differences.tsv), then
/// the output text strips (output_text_strips). The fork's side gets the paths alone. An unreadable or malformed
/// known-differences list is an error.
pub fn side_substitutions(subst_text: &str, side: &str) -> Result<Vec<(String, String)>, String> {
    let mut subs = read_substitutions(subst_text);
    if side == "tessera" {
        let list = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/known-differences.tsv");
        let text = fs::read_to_string(&list).map_err(|e| format!("{}: {e}", list.display()))?;
        subs.extend(known_mappings(&read_known_differences(&text)?));
        subs.extend(output_text_strips());
    }
    Ok(subs)
}

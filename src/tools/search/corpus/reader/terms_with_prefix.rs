//! `terms_with_prefix`: a range read over `search_terms`.

use persistence_kit::{Column, OrderClause, RowStore, StoragePredicate, TypedValue};

use crate::tools::search::corpus::row_text::row_text;

/// The upper bound appended to a prefix. Every term starting with the prefix sorts below `prefix + U+10FFFF` (text
/// compares by its UTF-8 bytes, which order as code points): a term's next character is a token character
/// (`fts_tokens`: letters, numbers, private use), never U+10FFFF, which is a noncharacter. U+FFFF, the bound the
/// fork's store uses for names, would miss terms continuing in the supplementary private-use planes, which unicode61
/// tokens may hold.
const PREFIX_END: char = '\u{10FFFF}';

/// Every term in `search_terms` (read through `rows`) that starts with `prefix`, in order.
pub(super) fn terms_with_prefix(rows: &dyn RowStore, prefix: &str) -> Result<Vec<String>, String> {
    let term = || Column::new("search_terms", "term");
    let range = StoragePredicate::And(vec![
        StoragePredicate::Gte(term(), TypedValue::Text(prefix.to_string())),
        StoragePredicate::Lt(term(), TypedValue::Text(format!("{prefix}{PREFIX_END}"))),
    ]);
    let found = rows
        .query(
            "search_terms",
            Some(&range),
            &[OrderClause::ascending(term())],
            None,
            None,
        )
        .map_err(|err| format!("search sidecar: reading search_terms: {err}"))?;
    found
        .iter()
        .map(|row| row_text(row, "search_terms", "term"))
        .collect()
}

/// Port of grep-core.ts `hitText` and `runRgBatch`'s JavaScript `trim`, including BOM but not NEL.
pub(super) fn trim_js_whitespace(text: &str) -> &str {
    text.trim_matches(|ch: char| {
        matches!(ch,
        '\u{0009}'..='\u{000d}' | ' ' | '\u{00a0}' | '\u{1680}' |
        '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' |
        '\u{205f}' | '\u{3000}' | '\u{feff}')
    })
}

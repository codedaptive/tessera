//! The output text Tessera's answers carry and the fork's do not (SPEC-codegraph-server rules 45, 47 and 49), mapped
//! back to the fork's text on Tessera's side before the compare. Output text is not compared (docs/MISSION "Done" 1),
//! and the fork's goldens are never rewritten to Tessera's wording, so the same entries still judge equal.

/// The `(literal, token)` pairs normalise_text runs on Tessera's answers, in order: rule 45's completeness line and
/// JSON object go, rule 47's empty wording becomes the fork's, rule 49's marks leave explore's relationship and flow
/// lines and impact's entries.
/// `\R` literals take their token literally, `\X` ones expand `${1}`; the rest are plain substrings.
pub fn output_text_strips() -> Vec<(String, String)> {
    [
        // Rule 45: the completeness line, alone on its line, and the blank lines before it.
        (r"\R(?m)\n+(?:Complete\.|May be missing edges: [^\n]*)$", ""),
        // Rule 45: orphans' JSON `completeness` object, the top-level object's last key.
        (r#"\R,\n  "completeness": \{[\s\S]*?\n  \}\n\}"#, "\n}"),
        // Rule 47: impact with no symbol inside, in the fork's own wording.
        (r#"\X(?m)^No impact found in the index for "(.*)"$"#, r#"**Impact: "${1}" affects 0 symbols**"#),
        // Rule 47: callers' empty single answer.
        (r#"No callers found in the index for ""#, r#"No callers found for ""#),
        // Rule 47: callers' empty section.
        ("- (no callers found in the index)", "- (no callers)"),
        // Rule 47: orphans' guessed heading, before the plain heading it starts with.
        (r"\R(?m)^symbols with no callers found unless the guess is right \(", "orphaned unless the guess is right ("),
        // Rule 47: orphans' heading.
        (r"\R(?m)^symbols with no callers found \(", "orphaned ("),
        // Rule 49: explore's relationship line marks, `[name only]`, `[low confidence <n>]` or both, in that order.
        (r"\X(?m)^(- .+ → .+?)(?: \[name only\])?(?: \[low confidence [^\]\n]+\])?$", "${1}"),
        // Rule 49: impact's entry mark, a plain substring so a name holding brackets stays whole.
        (" [reached only through uncertain edges]", ""),
        // Rule 49: explore's flow line marks, `[name only]`, `[low confidence <n>]` or both, in that order.
        (r"\X(?m)^(   ↓ .*?)(?: \[name only\])?(?: \[low confidence [^\]\n]+\])?$", "${1}"),
    ]
    .into_iter()
    .map(|(literal, token)| (literal.to_string(), token.to_string()))
    .collect()
}

//! The output text Tessera's answers carry and the fork's do not (SPEC-codegraph-server rules 45,
//! 47, 49 and 53), mapped back to the fork's text on Tessera's side before the compare. Output text
//! is not compared (docs/MISSION "Done" 1), and the fork's goldens are never rewritten to Tessera's
//! wording, so the same entries still judge equal.
//!
//! Impact's entry mark is also taken off by scorecard/strip_marks, from the same UNCERTAIN_MARK,
//! but the two stay apart: these strips run on a whole answer through normalise_text's literal
//! forms and must leave every other line as it is, while strip_marks takes the marks off one line
//! the scorecard already knows is an entry and returns their parts (confidence, name only) for
//! scoring.
use crate::uncertain_mark::UNCERTAIN_MARK;

/// The top-level JSON keys (2-space indent) Tessera's callers, impact and orphans `-j` answers add
/// (rules 45 and 53).
const TOP_KEYS: &str = r#""(?:completeness|indexState|staleFiles)""#;
/// A pretty-printed value of a top-level key: an empty array or object on its line, or one that
/// runs to the first line that is its closing bracket at 2-space indent (nested lines sit deeper).
const TOP_VALUE: &str = r"(?:\[\]|\{\}|[\[{][\s\S]*?\n  [\]}])";

/// The `(literal, token)` pairs normalise_text runs on Tessera's answers, in order: rule 45's
/// completeness line, an unsettled read's answer, rule 53's `Stale:` and `Index:` lines at the
/// answer's foot and the JSON keys of rules 45, 49 and 53 go, rule 47's empty wording becomes the
/// fork's, rule 49's marks leave explore's relationship and flow lines and impact's entries.
/// `\R` literals take their token literally, `\X` ones expand `${n}` from their groups (a group
/// that did not take part expands to nothing); the rest are plain substrings.
pub fn output_text_strips() -> Vec<(String, String)> {
    let top_after = format!(r"\R,\n  {TOP_KEYS}: {TOP_VALUE}");
    let top_first = format!(
        r"\X(?m)^(\{{\n)  {TOP_KEYS}: {TOP_VALUE},\n|^(\{{)\n  {TOP_KEYS}: {TOP_VALUE}\n(\}})"
    );
    let state_block = r"\n\n?(?:Stale: [^\n]*\n)*Index: [^\n]* write \d+(?:\nIndex: [^\n]* write \d+)*";
    let after_foot = concat!(
        r"\n*(?:\nCheckpoint: [^\n]*(?:\nNote: [^\n]*)?\n*)?",
        r"(?:\n--- (?:stderr|exit -?\d+) ---(?:\n[\s\S]*)?)?"
    );
    let state_foot = format!(r"\X{state_block}({after_foot})\z");
    let impact_mark = format!(
        r"\X(?m)(^ *\d+\t[^\n]*)|(^|, )([^\s][^\n]*?:\d+) {}",
        regex::escape(UNCERTAIN_MARK)
    );
    [
        // Rule 45: the completeness line, alone on its line, and the blank lines before it.
        (
            r"\R(?m)\n+(?:Complete\.|May be missing edges: [^\n]*)$".to_string(),
            "",
        ),
        // Rules 45 and 53: an unsettled read (the index changed during every read) has no body, so
        // its completeness line starts the text, with no line before it for the strip above to
        // take; it goes with the `Index:` lines (one per layer, never none) and the newline after
        // them, leaving only a stderr or exit trailer.
        (
            r"\R\AMay be missing edges: [^\n]*(?:\nIndex: [^\n]* write \d+)+\n?".to_string(),
            "",
        ),
        // Rule 53: the `Stale: <path>` lines and the `Index: <revision> write <count>` lines (at least
        // one) that end the tool's text, with any blank line before them. Only at the foot:
        // nothing after them but blank lines, the fresh `Checkpoint:` footer (and its `Note:`), and
        // the `--- stderr ---` or `--- exit N ---` trailer, all kept. The same words elsewhere
        // (quoted source, a docstring) stay, and so does the fork's status `Index: <path>` line,
        // which has no `write <count>`.
        (state_foot, "${1}"),
        // Rules 45 and 53: a top-level `completeness`, `indexState` or `staleFiles` after another
        // key, with the comma before it, so the key after it (or the closing brace) keeps its own
        // place.
        (top_after, ""),
        // The same keys as the first key, once the first strip has taken any after it: the comma
        // after it goes when another key follows; the object is `{}` when it was the only key left.
        (top_first, "${1}${2}${3}"),
        // Rule 49: an impact entry's `uncertainPath`, with the comma before it (it is never an
        // entry's first key).
        (r#"\R,\n +"uncertainPath": (?:true|false)"#.to_string(), ""),
        // Rule 49: a marked edge's own `confidence` and `nameOnly`, the pair always together and in
        // that order; the `confidence` inside its `metadata` is followed by other keys, the fork
        // has it, and it stays.
        (
            r#"\R,\n +"confidence": [^,\n]+,\n +"nameOnly": (?:true|false)"#.to_string(),
            "",
        ),
        // Rule 47: impact with no symbol inside, in the fork's own wording (src/mcp/tools.ts:10063,
        // fork 4fdda779).
        (
            r#"\X(?m)^No impact found in the index for "(.*)"$"#.to_string(),
            r#"**Impact: "${1}" affects 0 symbols**"#,
        ),
        // Rule 47: callers' empty single answer.
        (
            r#"No callers found in the index for ""#.to_string(),
            r#"No callers found for ""#,
        ),
        // Rule 47: callers' empty section.
        (
            "- (no callers found in the index)".to_string(),
            "- (no callers)",
        ),
        // Rule 47: orphans' guessed heading, before the plain heading it starts with.
        (
            r"\R(?m)^symbols with no callers found unless the guess is right \(".to_string(),
            "orphaned unless the guess is right (",
        ),
        // Rule 47: orphans' heading.
        (
            r"\R(?m)^symbols with no callers found \(".to_string(),
            "orphaned (",
        ),
        // Rule 49: explore's relationship line marks, `[name only]`, `[low confidence <n>]` or
        // both, in that order.
        (
            r"\X(?m)^(- .+ → .+?)(?: \[name only\])?(?: \[low confidence [^\]\n]+\])?$".to_string(),
            "${1}",
        ),
        // Rule 49: impact's entry mark, after a `name:line` entry at a line start or after ", "
        // (several per line; the shortest `name:line` before the mark, so a name holding brackets
        // stays whole). A quoted source line (`<spaces><line number><tab>`) matches the first
        // branch whole and is written back as it was, so a mark in source text stays.
        (impact_mark, "${1}${2}${3}"),
        // Rule 49: explore's flow line marks, `[name only]`, `[low confidence <n>]` or both, in
        // that order.
        (
            r"\X(?m)^(   ↓ .*?)(?: \[name only\])?(?: \[low confidence [^\]\n]+\])?$".to_string(),
            "${1}",
        ),
    ]
    .into_iter()
    .map(|(literal, token)| (literal, token.to_string()))
    .collect()
}

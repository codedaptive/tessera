//! `render_symbol_text`: `codegraph_symbol`'s JSON answer as the lines `<program> symbol` prints.

use super::answer_span::answer_span;
use super::answer_word::answer_word;
use super::xiu_state_lines::xiu_state_lines;
use serde_json::Value;

/// The answer's lines, then `xiu_state_lines`. A `candidates` list that is empty is the `not_found` words; one
/// that is not lists each candidate as `  <id>  <kind>  <file>:<start>-<end>`. Otherwise one symbol (an object with
/// a `name`) is `<id>`, `<kind> <name>  <file>:<start>-<end>  bytes <start>-<end>` and `hash <hash>`, then a blank
/// line and its source as the file's lines when it has one; an id the index does not cover is `<id>`,
/// `<file>: <not_indexed>` and `hash <hash>`; a stale id with nothing positional is `<id>` and `hash <hash>`. A place
/// or byte span is left out when the answer has none. A stale symbol's or candidate's file is a `Stale:` line.
pub(crate) fn render_symbol_text(answer: &Value) -> String {
    let mut stale = Vec::new();
    let body = match answer["candidates"].as_array() {
        Some(candidates) if candidates.is_empty() => format!("{}\n", answer_word(answer, "not_found")),
        Some(candidates) => candidates_text(candidates, &mut stale),
        None => symbol_text(answer),
    };
    if answer["stale"] == true {
        stale.push(answer_word(answer, "file").to_string());
    }
    body + &xiu_state_lines(&stale, answer)
}

/// The candidates' lines; each stale candidate's file is added to `stale`.
fn candidates_text(candidates: &[Value], stale: &mut Vec<String>) -> String {
    let mut text = String::from("Several symbols match; ask again with an id:\n");
    for candidate in candidates {
        let place = place(candidate).map_or(String::new(), |place| format!("  {place}"));
        text += &format!("  {}  {}{place}\n", answer_word(candidate, "id"), answer_word(candidate, "kind"));
        if candidate["stale"] == true {
            stale.push(answer_word(candidate, "file").to_string());
        }
    }
    text
}

fn symbol_text(answer: &Value) -> String {
    let (id, file, hash) = (answer_word(answer, "id"), answer_word(answer, "file"), answer_word(answer, "hash"));
    if let Some(words) = answer["not_indexed"].as_str() {
        return format!("{id}\n{file}: {words}\nhash {hash}\n");
    }
    if answer.get("name").is_none() {
        return format!("{id}\nhash {hash}\n");
    }
    let place = place(answer).map_or(String::new(), |place| format!("  {place}"));
    let bytes =
        answer_span(answer, "start_byte", "end_byte").map_or(String::new(), |bytes| format!("  bytes {bytes}"));
    let (kind, name) = (answer_word(answer, "kind"), answer_word(answer, "name"));
    let mut text = format!("{id}\n{kind} {name}{place}{bytes}\nhash {hash}\n");
    if let Some(source) = answer["source"].as_str() {
        text += "\n";
        text += source;
        if !source.ends_with('\n') {
            text.push('\n');
        }
    }
    text
}

/// `<file>:<start_line>-<end_line>`, or None without both lines.
fn place(symbol: &Value) -> Option<String> {
    answer_span(symbol, "start_line", "end_line").map(|lines| format!("{}:{lines}", answer_word(symbol, "file")))
}

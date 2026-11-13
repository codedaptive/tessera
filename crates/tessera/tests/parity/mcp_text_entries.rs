//! The symbols an MCP tool's text answer shows, as objects the correct-answer check can match.
use serde_json::{json, Value};

/// One object per (symbol, line number) shown in the lines before the first line starting `--- ` (the stderr and
/// exit markers), with string fields `name`, `kind` (only when the text shows one), `filePath` and `line`. Read from
/// four shapes: a list item `- NAME (KIND) - PATH:L1[, L2...]` with optional trailing text after ` — `; a heading
/// `**NAME** (KIND)` whose next non-blank line is `PATH:LINE` or `**Location:** PATH:LINE`; a `**Calls →**` or
/// `**Called by ←**` trail of `NAME (PATH:L1[, L2...])` items; and file-symbols items ``- `NAME` (KIND) ... — :LINE``
/// under a `**PATH** — ...` header. `+N more` counts are not lines and are skipped.
pub fn mcp_text_entries(text: &str) -> Vec<Value> {
    let lines: Vec<&str> = text.lines().take_while(|l| !l.starts_with("--- ")).collect();
    let mut out = Vec::new();
    let mut file = None;
    for (i, line) in lines.iter().enumerate() {
        if let Some(path) = file_header(line) {
            file = Some(path);
        } else if let Some(rest) = line.strip_prefix("- `") {
            file.and_then(|path| symbol_item(rest, path)).into_iter().for_each(|e| out.push(e));
        } else if let Some(rest) = line.strip_prefix("- ") {
            list_item(rest, &mut out);
        } else if let Some(rest) = trail_items(line) {
            trail(rest, &mut out);
        } else if let Some((name, kind)) = heading(line) {
            let next = lines[i + 1..].iter().find(|l| !l.trim().is_empty());
            let loc = next.map(|l| l.strip_prefix("**Location:** ").unwrap_or(l));
            push_located(name, Some(kind), loc.unwrap_or_default(), &mut out);
        }
    }
    out
}

/// `**PATH** — ...`: the file a file-symbols answer lists.
fn file_header(line: &str) -> Option<&str> {
    let (path, _) = line.strip_prefix("**")?.split_once("** — ")?;
    is_word(path).then_some(path)
}

/// ``NAME` (KIND) [signature] — :LINE`, after the leading ``- ` ``.
fn symbol_item(rest: &str, path: &str) -> Option<Value> {
    let (name, after) = rest.split_once("` (")?;
    let (kind, _) = after.split_once(')')?;
    let (_, line) = after.rsplit_once(" — :")?;
    is_number(line).then(|| entry(name, Some(kind), path, line))
}

/// `NAME (KIND) - PATH:L1[, L2...][ — text]`, after the leading `- `.
fn list_item(rest: &str, out: &mut Vec<Value>) {
    let Some((head, loc)) = rest.split_once(") - ") else { return };
    let Some((name, kind)) = head.rsplit_once(" (") else { return };
    let loc = loc.split_once(" — ").map_or(loc, |(l, _)| l);
    push_located(name, Some(kind), loc, out);
}

/// The items of a `**Calls →**` or `**Called by ←**` line.
fn trail_items(line: &str) -> Option<&str> {
    line.strip_prefix("**Calls →** ").or_else(|| line.strip_prefix("**Called by ←** "))
}

/// `NAME (PATH:L1[, L2...]), ...`; a trailing `+N more` has no parenthesis and ends the loop.
fn trail(mut rest: &str, out: &mut Vec<Value>) {
    while let Some((name, after)) = rest.split_once(" (") {
        let Some((loc, tail)) = after.split_once(')') else { return };
        push_located(name.trim_start_matches(", "), None, loc, out);
        rest = tail;
    }
}

/// `**NAME** (KIND)` as the whole line.
fn heading(line: &str) -> Option<(&str, &str)> {
    let (name, kind) = line.strip_prefix("**")?.split_once("** (")?;
    let kind = kind.trim_end().strip_suffix(')')?;
    (!name.is_empty() && is_word(kind)).then_some((name, kind))
}

/// One entry per line number of `PATH:L1[, L2...]`; none when `loc` is not that shape.
fn push_located(name: &str, kind: Option<&str>, loc: &str, out: &mut Vec<Value>) {
    let Some((path, lines)) = loc.trim().rsplit_once(':') else { return };
    if !is_word(path) {
        return;
    }
    let numbers = lines.split(", ").filter(|l| is_number(l));
    out.extend(numbers.map(|l| entry(name, kind, path, l)));
}

fn entry(name: &str, kind: Option<&str>, path: &str, line: &str) -> Value {
    let mut e = json!({"name": name, "filePath": path, "line": line});
    if let Some(kind) = kind {
        e["kind"] = json!(kind);
    }
    e
}

fn is_word(s: &str) -> bool {
    !s.is_empty() && !s.contains(char::is_whitespace)
}

fn is_number(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

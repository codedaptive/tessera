use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::server::projects::ProjectHandle;
use crate::store::location::database_path;
use crate::store::{StoreBatch, StoreError};
use crate::sync::{ChangesSinceIndexOptions, PendingChangeCounts};
use crate::tools::project::test_project::TestProject;

use super::change_counts::ChangeCounts;
use super::read_status_changes::read_status_changes;
use super::render_status::render_status;
use super::status_facts::StatusFacts;

const UNKNOWN_LINE: &str = "**Changes since index:** unknown (measurement timed out or failed; do not assume the index is current)";

fn measured(added: usize, modified: usize, removed: usize) -> PendingChangeCounts {
    PendingChangeCounts {
        added,
        modified,
        removed,
    }
}

fn unreadable() -> StoreError {
    StoreError::Unreadable {
        path: PathBuf::from("index.db"),
        reason: "the test's failed measurement".into(),
    }
}

fn status_text(changes: Option<ChangeCounts>) -> String {
    render_status(
        &StatusFacts {
            changes,
            ..StatusFacts::default()
        },
        None,
    )
}

#[test]
fn tools_status_changes_seam_hands_the_measurement_the_trusted_root_reader_and_defaults() {
    let project = TestProject::new("status-changes-seam-inputs", &[], false);
    let opened = project.open();
    let changes = read_status_changes(&opened, |root, store, options| {
        let defaults = ChangesSinceIndexOptions::default();
        assert_eq!(root, ProjectHandle::root(&opened));
        assert!(std::ptr::eq(store, opened.graph().store()));
        assert_eq!(store.path(), database_path(root).as_path());
        let batch = StoreBatch {
            nodes: &[],
            edges: &[],
            references: &[],
            files: &[],
        };
        assert!(
            matches!(store.write_batch(&batch), Err(StoreError::ReadOnly)),
            "the measurement's store must be a reader"
        );
        assert_eq!(options.scan, defaults.scan);
        assert_eq!(options.timeout, defaults.timeout);
        let sampled = (options.clock)();
        assert!(
            sampled <= Instant::now()
                && Instant::now().duration_since(sampled) < Duration::from_secs(60)
        );
        Ok(Some(PendingChangeCounts::default()))
    });
    assert_eq!(changes, Some(ChangeCounts::default()));
}

#[test]
fn tools_status_changes_seam_maps_each_measured_count_to_its_own_field() {
    let project = TestProject::new("status-changes-seam-fields", &[], false);
    let changes = read_status_changes(&project.open(), |_, _, _| Ok(Some(measured(2, 1, 3))));
    assert_eq!(
        changes,
        Some(ChangeCounts {
            added: 2,
            modified: 1,
            removed: 3
        })
    );
}

#[test]
fn tools_status_changes_seam_keeps_a_measured_zero_as_counts_not_unknown() {
    let project = TestProject::new("status-changes-seam-zero", &[], false);
    let changes = read_status_changes(&project.open(), |_, _, _| Ok(Some(measured(0, 0, 0))));
    assert_eq!(changes, Some(ChangeCounts::default()));
}

#[test]
fn tools_status_changes_seam_maps_no_answer_to_unknown() {
    let project = TestProject::new("status-changes-seam-none", &[], false);
    let changes = read_status_changes(&project.open(), |_, _, _| Ok(None));
    assert_eq!(changes, None);
}

#[test]
fn tools_status_changes_seam_maps_a_failed_measurement_to_unknown() {
    let project = TestProject::new("status-changes-seam-err", &[], false);
    let changes = read_status_changes(&project.open(), |_, _, _| Err(unreadable()));
    assert_eq!(changes, None);
}

#[test]
fn tools_status_changes_seam_renders_the_counts_or_the_unknown_line() {
    let project = TestProject::new("status-changes-seam-render", &[], false);
    let opened = project.open();
    let counted = read_status_changes(&opened, |_, _, _| Ok(Some(measured(2, 1, 3))));
    assert!(status_text(counted)
        .contains("\n**Changes since index:** 2 added, 1 modified, 3 removed\n"));
    let none = read_status_changes(&opened, |_, _, _| Ok(None));
    assert!(status_text(none).contains(&format!("\n{UNKNOWN_LINE}\n")));
    let failed = read_status_changes(&opened, |_, _, _| Err(unreadable()));
    assert!(status_text(failed).contains(&format!("\n{UNKNOWN_LINE}\n")));
}

/// Unit routes must not reach the owner. The runtime wrappers (`read_status_facts`, `handle_status`, the table's
/// `codegraph_status` call) read the real measurement, so a unit test that calls one is owner-backed. The audit checks
/// selected test sources with comments removed and literals blanked, retaining sanitized strings in the registry test.
#[test]
fn tools_status_unit_routes_reach_the_injected_seam_not_the_owner_reaching_runtime() {
    let sample = code_only(
        "// read_status_facts(x)\n/* handle_status( */\nlet a = \"read_status_facts(\";\nlet b = r#\"handle_status(\"#;\nlet c = '\"';\nuse super::handle_status::handle_status;\n",
        false,
    );
    assert!(
        !names_outside_imports(&sample, "read_status_facts"),
        "{sample}"
    );
    assert!(!names_outside_imports(&sample, "handle_status"), "{sample}");
    assert!(names_outside_imports(
        &code_only("let x = read_status_facts(&p);", false),
        "read_status_facts"
    ));

    let facts = code_only(include_str!("read_status_facts_tests.rs"), false);
    let handle = code_only(include_str!("handle_status_tests.rs"), false);
    let registry = code_only(
        include_str!("../../registry/project_tool_call_tests.rs"),
        true,
    );
    let status = fn_body(
        &registry,
        "answers_from_the_nearest_index_through_the_servers_table",
    );
    let squeezed: String = status.chars().filter(|c| !c.is_whitespace()).collect();
    let mut breaches = Vec::new();
    if names_outside_imports(&facts, "read_status_facts") {
        breaches.push("read_status_facts_tests.rs calls the runtime read_status_facts");
    }
    if !names_outside_imports(&facts, "read_status_facts_with_measure") {
        breaches.push("read_status_facts_tests.rs does not use read_status_facts_with_measure");
    }
    if names_outside_imports(&handle, "handle_status") {
        breaches.push("handle_status_tests.rs calls the runtime handle_status");
    }
    if !names_outside_imports(&handle, "handle_status_with_measure") {
        breaches.push("handle_status_tests.rs does not use handle_status_with_measure");
    }
    if names_outside_imports(status, "tool_registry") {
        breaches.push("the registry status test reaches the production tool_registry");
    }
    if squeezed.contains("call(\"codegraph_status\"") {
        breaches
            .push("the registry status test calls codegraph_status through the production table");
    }
    if !names_outside_imports(status, "call_with_answer")
        || !names_outside_imports(status, "handle_status_with_measure")
    {
        breaches.push(
            "the registry status test does not inject its measurement through call_with_answer",
        );
    }
    assert!(
        breaches.is_empty(),
        "owner-reaching unit routes:\n{}",
        breaches.join("\n")
    );
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Source with comments removed and string and char literals blanked. With
/// `keep_strings`, string contents stay, with every non-identifier character turned into `_`, so braces inside a
/// string cannot unbalance a body and a tool name in a string can still be read.
fn code_only(source: &str, keep_strings: bool) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut out = String::with_capacity(source.len());
    let mut i = 0;
    while i < chars.len() {
        let next = chars.get(i + 1).copied();
        if chars[i] == '/' && next == Some('/') {
            i = chars[i..]
                .iter()
                .position(|&c| c == '\n')
                .map_or(chars.len(), |p| i + p);
        } else if chars[i] == '/' && next == Some('*') {
            i = block_comment_end(&chars, i);
        } else if let Some(hashes) = raw_string_hashes(&chars, i) {
            let body = i + hashes + 2;
            let close = raw_string_close(&chars, body, hashes);
            push_string(&mut out, &chars[body..close], keep_strings);
            i = (close + hashes + 1).min(chars.len());
        } else if chars[i] == '"' {
            let close = quoted_string_close(&chars, i + 1);
            push_string(&mut out, &chars[i + 1..close], keep_strings);
            i = close + 1;
        } else if chars[i] == '\'' {
            i = char_literal_or_lifetime(&chars, i, &mut out);
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

fn push_string(out: &mut String, content: &[char], keep_strings: bool) {
    out.push('"');
    if keep_strings {
        out.extend(content.iter().map(|&c| if is_ident(c) { c } else { '_' }));
    }
    out.push('"');
}

/// Where the block comment starting at `i` ends, counting nested comments as Rust does.
fn block_comment_end(chars: &[char], i: usize) -> usize {
    let mut depth = 0usize;
    let mut k = i;
    while k < chars.len() {
        match (chars[k], chars.get(k + 1).copied()) {
            ('/', Some('*')) => {
                depth += 1;
                k += 2;
            }
            ('*', Some('/')) => {
                depth -= 1;
                k += 2;
                if depth == 0 {
                    return k;
                }
            }
            _ => k += 1,
        }
    }
    chars.len()
}

/// The number of `#`s in a raw string opening (`r"` or `r#"`) that starts at `i`.
fn raw_string_hashes(chars: &[char], i: usize) -> Option<usize> {
    if chars[i] != 'r' || (i > 0 && is_ident(chars[i - 1])) {
        return None;
    }
    let hashes = chars[i + 1..].iter().take_while(|&&c| c == '#').count();
    (chars.get(i + 1 + hashes) == Some(&'"')).then_some(hashes)
}

/// Where a raw string whose body starts at `body` closes: a quote followed by `hashes` `#`s, or the end.
fn raw_string_close(chars: &[char], body: usize, hashes: usize) -> usize {
    (body..chars.len())
        .find(|&k| {
            chars[k] == '"'
                && chars[k + 1..]
                    .iter()
                    .take(hashes)
                    .filter(|&&c| c == '#')
                    .count()
                    == hashes
        })
        .unwrap_or(chars.len())
}

/// Where a string whose body starts at `from` closes: its first unescaped quote, or the end.
fn quoted_string_close(chars: &[char], from: usize) -> usize {
    let mut k = from;
    while k < chars.len() {
        match chars[k] {
            '\\' => k += 2,
            '"' => return k,
            _ => k += 1,
        }
    }
    chars.len()
}

/// Skips a char literal at `i` (`'x'`, `'\n'`, `'"'`), or emits a lifetime's quote and moves past it.
fn char_literal_or_lifetime(chars: &[char], i: usize, out: &mut String) -> usize {
    if chars.get(i + 1) == Some(&'\\') {
        return chars
            .get(i + 3..)
            .unwrap_or_default()
            .iter()
            .position(|&c| c == '\'')
            .map_or(chars.len(), |p| i + 4 + p);
    }
    if chars.get(i + 2) == Some(&'\'') {
        return i + 3;
    }
    out.push('\'');
    i + 1
}

/// Byte offsets where `word` occurs as a whole identifier.
fn word_positions<'a>(text: &'a str, word: &'a str) -> impl Iterator<Item = usize> + 'a {
    text.match_indices(word)
        .map(|(at, _)| at)
        .filter(move |&at| {
            let before = text[..at].chars().next_back();
            let after = text[at + word.len()..].chars().next();
            !before.is_some_and(is_ident) && !after.is_some_and(is_ident)
        })
}

/// `code` with its `use` items removed. `use` is a keyword, so only items carry it.
fn without_use_items(code: &str) -> String {
    let mut out = String::with_capacity(code.len());
    let mut kept_to = 0;
    for at in word_positions(code, "use") {
        if at < kept_to {
            continue;
        }
        let end = code[at..]
            .find(';')
            .map_or(code.len(), |semi| at + semi + 1);
        out.push_str(&code[kept_to..at]);
        kept_to = end;
    }
    out.push_str(&code[kept_to..]);
    out
}

/// Whether `name` is used in `code` as a call or a value, not only imported or named as a module path (`name::`).
fn names_outside_imports(code: &str, name: &str) -> bool {
    let uses_removed = without_use_items(code);
    let mut positions = word_positions(&uses_removed, name);
    positions.any(|at| {
        !uses_removed[at + name.len()..]
            .trim_start()
            .starts_with("::")
    })
}

/// The body of the function `name` in `code`, braces included.
fn fn_body<'a>(code: &'a str, name: &str) -> &'a str {
    let head = code
        .find(&format!("fn {name}("))
        .expect("the audited test is in the registry file");
    let open = head + code[head..].find('{').expect("the test has a body");
    let mut depth = 0usize;
    for (offset, c) in code[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return &code[open..=open + offset];
                }
            }
            _ => {}
        }
    }
    &code[open..]
}

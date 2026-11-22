//! The writes other Python files make to a module global.

use std::sync::LazyLock;

use ::regex::Regex;
use ::resolve_base::cached_regex::cached_regex;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::python::is_python_word_char;
use ::resolve_base::python::module_scope::{
    python_assignment, python_main_block_lines, python_member_lines, python_statement_starts,
    PythonAssignmentParts,
};
use ::shared::{is_test_path, Node};

use super::{
    python_constructor_call, python_module_aliases, python_statement_text, ExternalWrites, PythonGlobalWrite,
};

/// Fork `(?:^|\/)conftest\.py$` (name-matcher.ts:1255): pytest's `conftest.py`, wherever it sits.
static CONFTEST: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?:^|/)conftest\.py$").ok());
/// What follows `<recv>.__dict__` in the fork's dynamic write (:1282): `[` or `.update(`.
static DICT_WRITE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^\s*(?:\[|\.\s*update\s*\()").ok());

/// The writes to module global `global` from other Python files (fork `pythonExternalWrites`,
/// name-matcher.ts:1266-1306). Candidates are the indexed `.py`/`.pyi` files whose text spells the name after a `.`
/// or a quote, or spells `__dict__` (fork `pythonWriteCandidates`, :1317-1341), in path order. A test file
/// (`is_test_path`, or a `conftest.py`) reads any dotted name as the receiver; a production file reads only the
/// spellings of the global's module it imports (`python_module_aliases`, its aliases and ambiguous spellings), and
/// is skipped when it has none. A statement there (outside a `__main__` block, continuation lines joined) writes the
/// global when an assignment target is `<recv>.<name>` not read further (`attribute_target`), or it calls
/// `setattr`/`patch.object` with `<recv>, '<name>'`, or writes `<recv>.__dict__` (`[` or `.update(`). A test file
/// that writes it is a writer. In a production file, a write whose one plain target is `<alias>.<name>` (an
/// unambiguous spelling, an annotation allowed) adds the class its value constructs, or nothing for `None`; any
/// other write (another value, several targets, an augmented one, a dynamic one, an ambiguous spelling) makes the
/// type unknown, and the scan stops there.
pub(crate) fn python_external_writes(global: &Node, ctx: &dyn ResolutionContext) -> ExternalWrites {
    let mut out = ExternalWrites::default();
    let name = global.name.as_str();
    for file in write_candidates(name, ctx) {
        if file == global.file_path {
            continue;
        }
        let test = is_test_path(&file) || CONFTEST.as_ref().is_some_and(|re| re.is_match(&file));
        let spellings = python_module_aliases(&file, &global.file_path, ctx);
        if !test && spellings.aliases.is_empty() && spellings.ambiguous.is_empty() {
            continue;
        }
        let receivers = (!test).then(|| [&spellings.aliases[..], &spellings.ambiguous[..]].concat());
        let writes = written_statements(&file, name, receivers.as_deref(), ctx);
        if test {
            if !writes.is_empty() {
                out.writers.insert(file);
            }
            continue;
        }
        for assignment in &writes {
            match written_type(assignment.as_ref(), &spellings.aliases, name) {
                Some(Some(r#type)) => out.writes.push(PythonGlobalWrite { r#type, file: file.clone() }),
                Some(None) => {}
                None => {
                    out.unknown = true;
                    return out;
                }
            }
        }
    }
    out
}

/// The statements of `file` that write `name` through one of `receivers` (any dotted name when `None`), in order,
/// each with its assignment parts when it is an assignment.
fn written_statements(
    file: &str,
    name: &str,
    receivers: Option<&[String]>,
    ctx: &dyn ResolutionContext,
) -> Vec<Option<PythonAssignmentParts>> {
    let lines = python_member_lines(file, ctx);
    let statements = python_statement_starts(file, ctx);
    let script = python_main_block_lines(file, ctx);
    (0..lines.len())
        .filter(|&i| statements.get(i).copied().unwrap_or(false) && !script.contains(&i))
        .map(|i| python_statement_text(&lines, &statements, i))
        .filter(|statement| statement.contains(name))
        .filter_map(|statement| {
            let assignment = python_assignment(&statement);
            let assigned = assignment
                .as_ref()
                .is_some_and(|a| a.targets.iter().any(|t| attribute_target(t.trim(), name, receivers)));
            (assigned || dynamic_write(&statement, name, receivers)).then_some(assignment)
        })
        .collect()
}

/// What one production write gives (fork :1295-1302): `Some(Some(class))` for a lone plain target matching
/// `^<alias>\.<name>(?:\s*:[^=]*)?$` whose value is a constructor call, `Some(None)` for such a target given `None`,
/// and `None` (the type is unknown) for anything else.
fn written_type(
    assignment: Option<&PythonAssignmentParts>,
    aliases: &[String],
    name: &str,
) -> Option<Option<String>> {
    let value = assignment
        .filter(|a| a.targets.len() == 1 && !a.augmented && exact_target(a.targets[0].trim(), aliases, name))
        .map_or("", |a| a.value.trim());
    if value == "None" {
        return Some(None);
    }
    python_constructor_call(value).map(Some)
}

/// Whether `target` is `<alias>.<name>`, optionally annotated (`: T`, no `=`), for one of `aliases`.
fn exact_target(target: &str, aliases: &[String], name: &str) -> bool {
    aliases.iter().any(|alias| {
        target
            .strip_prefix(alias.as_str())
            .and_then(|rest| rest.strip_prefix('.'))
            .and_then(|rest| rest.strip_prefix(name))
            .is_some_and(|rest| {
                rest.is_empty() || rest.trim_start().strip_prefix(':').is_some_and(|t| !t.contains('='))
            })
    })
}

/// The Python files that may write `name`, in path order: text spelling `.name`, `'name`, `"name` or `__dict__`.
fn write_candidates(name: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    let spellings = [format!(".{name}"), format!("'{name}"), format!("\"{name}")];
    let mut files: Vec<String> = ctx
        .get_all_files()
        .into_iter()
        .filter(|f| f.ends_with(".py") || f.ends_with(".pyi"))
        .filter(|f| {
            ctx.read_file(f).is_some_and(|text| {
                text.contains("__dict__") || spellings.iter().any(|s| text.contains(s.as_str()))
            })
        })
        .collect();
    files.sort();
    files
}

/// Whether `statement` writes `name` dynamically (fork :1281-1282): `setattr(<recv>, '<name>'` or
/// `patch.object(<recv>, '<name>'` after a word boundary, or `<recv>.__dict__` followed by `[` or `.update(`.
fn dynamic_write(statement: &str, name: &str, receivers: Option<&[String]>) -> bool {
    let receiver = receivers.map_or_else(
        || "[A-Za-z0-9_.]+".to_string(),
        |rs| format!("(?:{})", rs.iter().map(|r| ::regex::escape(r)).collect::<Vec<_>>().join("|")),
    );
    let call = format!(
        r#"(?-u:\b)(?:setattr|patch\.object)\s*\(\s*{receiver}\s*,\s*['"]{}['"]"#,
        ::regex::escape(name)
    );
    cached_regex(&call).is_some_and(|re| re.is_match(statement))
        || statement.match_indices(".__dict__").any(|(at, dict)| {
            receiver_ends_at(statement, at, receivers)
                && DICT_WRITE.as_ref().is_some_and(|re| re.is_match(&statement[at + dict.len()..]))
        })
}

/// Whether the assignment target `target` matches the fork's `(?<![\w.])<recv>\.<name>\b(?!\s*[.\[(])`
/// (name-matcher.ts:1279), `\w` ASCII: a `.<name>` right after a receiver (`receiver_ends_at`), ending at a word
/// boundary and not followed, after any whitespace, by `.`, `[` or `(` (an attribute read further, not written).
/// Rust's regex has no look-around, so each `.<name>` is checked by hand.
fn attribute_target(target: &str, name: &str, receivers: Option<&[String]>) -> bool {
    let attribute = format!(".{name}");
    target.match_indices(attribute.as_str()).any(|(at, _)| {
        let rest = &target[at + attribute.len()..];
        receiver_ends_at(target, at, receivers)
            && name.chars().next_back().is_some_and(is_python_word_char)
                != rest.chars().next().is_some_and(is_python_word_char)
            && !matches!(rest.trim_start().chars().next(), Some('.' | '[' | '('))
    })
}

/// Whether a receiver ends at byte `at` of `text`, its run not inside a longer dotted name (the fork's
/// `(?<![\w.])`). With `receivers` it is one of them; without, any dotted run of word characters and `.`, so one
/// word character or `.` right before `at` is enough.
fn receiver_ends_at(text: &str, at: usize, receivers: Option<&[String]>) -> bool {
    let dotted = |c: char| is_python_word_char(c) || c == '.';
    let head = &text[..at];
    match receivers {
        None => head.chars().next_back().is_some_and(dotted),
        Some(receivers) => receivers.iter().any(|r| {
            head.strip_suffix(r.as_str()).is_some_and(|before| !before.chars().next_back().is_some_and(dotted))
        }),
    }
}

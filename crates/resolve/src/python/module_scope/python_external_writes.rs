//! The writes other Python files make to a module global.

use std::sync::LazyLock;

use ::regex::Regex;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::python::module_scope::{
    python_assignment, python_main_block_lines, python_member_lines, python_statement_starts,
};
use ::shared::{is_test_path, Node};

use super::{python_statement_text, ExternalWrites};
use crate::cached_regex::cached_regex;

/// Fork `(?:^|\/)conftest\.py$` (name-matcher.ts:1255): pytest's `conftest.py`, wherever it sits.
static CONFTEST: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?:^|/)conftest\.py$").ok());

/// The writes to module global `global` from other Python files (fork `pythonExternalWrites`,
/// name-matcher.ts:1266-1306). Candidates are the indexed `.py`/`.pyi` files whose text spells the name after a `.`
/// or a quote, or spells `__dict__` (fork `pythonWriteCandidates`, :1317-1341), in path order. A statement there
/// (outside a `__main__` block, continuation lines joined) writes it when an assignment target is `<recv>.<name>`
/// not read further (`attribute_target`), or it calls `setattr`/`patch.object` with `<recv>, '<name>'`, or writes
/// `<recv>.__dict__` (`[` or `.update(`); `<recv>` is any dotted name, as the fork reads a test file. A test file
/// (`is_test_path`, or a `conftest.py`) that writes it is a writer. Which module a production file's receiver names
/// is not read (the fork's `pythonModuleAliases`, :1198-1212, is not ported): any production write makes the type
/// unknown, toward no edge where the fork might type it.
pub(crate) fn python_external_writes(global: &Node, ctx: &dyn ResolutionContext) -> ExternalWrites {
    let mut out = ExternalWrites::default();
    let name = global.name.as_str();
    let Some(dynamic) = cached_regex(&format!(
        r#"(?-u:\b)(?:setattr|patch\.object)\s*\(\s*[A-Za-z0-9_.]+\s*,\s*['"]{name}['"]|[A-Za-z0-9_.]\.__dict__\s*(?:\[|\.\s*update\s*\()"#,
        name = ::regex::escape(name)
    )) else {
        return out;
    };
    for file in write_candidates(name, ctx) {
        if file == global.file_path {
            continue;
        }
        let test = is_test_path(&file) || CONFTEST.as_ref().is_some_and(|re| re.is_match(&file));
        let lines = python_member_lines(&file, ctx);
        let statements = python_statement_starts(&file, ctx);
        let script = python_main_block_lines(&file, ctx);
        let writes = (0..lines.len())
            .filter(|&i| statements.get(i).copied().unwrap_or(false) && !script.contains(&i))
            .map(|i| python_statement_text(&lines, &statements, i))
            .filter(|statement| statement.contains(name))
            .any(|statement| {
                python_assignment(&statement)
                    .is_some_and(|a| a.targets.iter().any(|t| attribute_target(t.trim(), name)))
                    || dynamic.is_match(&statement)
            });
        if !writes {
            continue;
        }
        if !test {
            out.unknown = true;
            return out;
        }
        out.writers.insert(file);
    }
    out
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

/// Whether the assignment target `target` matches the fork's `(?<![\w.])[\w.]+\.<name>\b(?!\s*[.\[(])`
/// (name-matcher.ts:1279), `\w` ASCII. The look-behind only asks the dotted run to start where a run starts, so a
/// match is a `.<name>` right after a word character or `.`, ending at a word boundary and not followed, after any
/// whitespace, by `.`, `[` or `(` (an attribute read further, not written). Rust's regex has no look-around, so each
/// `.<name>` is checked by hand.
fn attribute_target(target: &str, name: &str) -> bool {
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let attribute = format!(".{name}");
    target.match_indices(attribute.as_str()).any(|(at, _)| {
        let rest = &target[at + attribute.len()..];
        let before = target[..at].chars().next_back();
        before.is_some_and(|c| is_word(c) || c == '.')
            && name.chars().next_back().is_some_and(is_word) != rest.chars().next().is_some_and(is_word)
            && !matches!(rest.trim_start().chars().next(), Some('.' | '[' | '('))
    })
}

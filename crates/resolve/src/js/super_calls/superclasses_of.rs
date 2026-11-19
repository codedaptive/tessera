//! `superclasses_of`: the classes a TS/JS class `extends`.

use super::extends_clause::extends_clause;
use super::is_js_super_call_language::is_js_super_call_language;
use super::js_words::js_words;
use crate::import_scope::import_mappings_of;
use ::resolve_base::context::file_lines;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::default_export_binding;
use ::shared::Node;
use ::shared::NodeKind;

/// The lines a class header is read over: its first line and the 30 after it, as `header_of` reads one (fork
/// `typeHeader`, `name-matcher.ts:14435-14439`).
const HEADER_LINES: usize = 31;

/// What an `extends` clause names: classes by the name they are declared under, and whether it names a default
/// import, which is its module's default export whatever that class is called.
struct Extended {
    names: Vec<String>,
    default_import: bool,
}

/// The `extends` clause of `cls`'s own declaration (`extends_clause`), read from its first line through at most the
/// 30 after it and its last, each word a local name of one of the file's imports read as the name it is exported
/// under (`Store2 as S` makes `S` name `Store2`); `None` when its file or its `class` keyword cannot be read.
fn own_extends_clause(cls: &Node, ctx: &dyn ResolutionContext) -> Option<Extended> {
    let lines = file_lines(ctx, &cls.file_path)?;
    let first = cls.start_line.saturating_sub(1) as usize;
    let end = lines.len().min(cls.end_line as usize).min(first + HEADER_LINES);
    let clause = extends_clause(&lines.get(first..end)?.join("\n"))?;
    let imports = import_mappings_of(&cls.file_path, cls.language, ctx);
    let mut extended = Extended { names: Vec::new(), default_import: false };
    for (_, word) in js_words(&clause) {
        match imports.iter().find(|m| m.local_name == word) {
            Some(m) if m.is_default => extended.default_import = true,
            Some(m) => extended.names.push(m.exported_name.clone()),
            None => extended.names.push(word.to_string()),
        }
    }
    Some(extended)
}

/// Whether `cls` is its file's default export: declared `export default class …`, or named by `export default Name`
/// or an `export { Name as default }` clause (`default_export_binding`).
fn is_default_export(cls: &Node, ctx: &dyn ResolutionContext) -> bool {
    let Some(content) = ctx.read_file(&cls.file_path) else {
        return false;
    };
    let declared = content.lines().nth(cls.start_line.saturating_sub(1) as usize).is_some_and(|line| {
        let words = js_words(line);
        matches!(words.as_slice(), [(_, "export"), (_, "default"), ..])
    });
    declared || default_export_binding(&content).is_some_and(|name| name == cls.name)
}

/// The classes of the super-call languages that `cls` `extends` (fork `superclassesOf` over `getSuperclassNodes`,
/// `js-super-calls.ts:125-127`, `index.ts:1160-1170`): of its resolved supertype nodes, those its own header's
/// `extends` clause names, through the file's import aliases, or, for a default import, the one that is its module's
/// default export; so a class it `implements` is none. When the header cannot be read, every class among them, since
/// the supertype nodes alone cannot tell `extends` from `implements`.
pub(super) fn superclasses_of(cls: &Node, ctx: &dyn ResolutionContext) -> Vec<Node> {
    let extended = own_extends_clause(cls, ctx);
    ctx.get_supertype_nodes(&cls.id)
        .into_iter()
        .filter(|n| n.kind == NodeKind::Class && is_js_super_call_language(n.language))
        .filter(|n| {
            extended.as_ref().is_none_or(|e| {
                e.names.contains(&n.name) || (e.default_import && is_default_export(n, ctx))
            })
        })
        .collect()
}

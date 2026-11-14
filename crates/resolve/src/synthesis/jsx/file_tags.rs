//! `FileTags`: one file's tag reading for the jsx-render pass (4fdda779 callback-synthesizer.ts:2648-2738).

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use ::shared::{Language, Node, NodeKind};

use super::jsx_file::JsxFile;
use super::jsx_languages::is_jsx_family;
use super::line_owners::{line_owners, LineOwners};
use super::span_tags::SpanTags;

/// The file's parents and what reading their tags shares: the functions (methods, functions and components in a
/// JSX language), the line owners (#2587), the file's lines and its code (`jsx_code`, `None` where it gives up),
/// each span's tags once (`span_of`), the patterns the file destructures at its top (`destructured_at_top`), and
/// the imports map, read as the first parent's language.
pub(super) struct FileTags<'a> {
    pub(super) f: &'a JsxFile<'a>,
    pub(super) fns: Vec<&'a Node>,
    pub(super) owners: LineOwners,
    pub(super) lines: Vec<&'a str>,
    pub(super) code: Option<&'a str>,
    pub(super) spans: RefCell<HashMap<String, Rc<SpanTags>>>,
    pub(super) top_patterns: OnceCell<Vec<(isize, isize)>>,
    pub(super) top_binds: RefCell<HashMap<String, bool>>,
    pub(super) imports: OnceCell<HashMap<String, String>>,
    pub(super) imports_language: Language,
}

/// The file's tag reading; `None` when it holds no parent. `text` is its code where `code` is `Some`, else its
/// content.
pub(super) fn file_tags<'a>(
    f: &'a JsxFile<'a>,
    in_file: &'a [Node],
    code: Option<&'a str>,
    text: &'a str,
) -> Option<FileTags<'a>> {
    let fns: Vec<&Node> = in_file
        .iter()
        .filter(|n| matches!(n.kind, NodeKind::Method | NodeKind::Function | NodeKind::Component))
        .filter(|n| is_jsx_family(n.language))
        .collect();
    let lines: Vec<&str> = text.split('\n').collect();
    let owners = line_owners(in_file, &lines);
    let first = fns.first().copied().or(owners.values.first()).or(owners.file.as_ref())?;
    let imports_language = first.language;
    Some(FileTags {
        f,
        fns,
        owners,
        lines,
        code,
        spans: RefCell::new(HashMap::new()),
        top_patterns: OnceCell::new(),
        top_binds: RefCell::new(HashMap::new()),
        imports: OnceCell::new(),
        imports_language,
    })
}

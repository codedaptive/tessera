//! `FileTags`: one file's tag reading for the jsx-render pass (4fdda779 callback-synthesizer.ts:2648-2738).

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use ::shared::{Language, Node};

use super::jsx_file::JsxFile;
use super::line_owners::LineOwners;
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

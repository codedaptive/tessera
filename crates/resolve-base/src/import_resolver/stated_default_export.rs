//! `stated_default_export`: what a file's own `export default` statement exports.

use std::sync::OnceLock;

use regex::Regex;

use super::binding_kinds::BINDING_KINDS;
use super::blank_js_comments::blank_js_comments;
use super::default_value::DefaultValue;
use super::is_js_family_file::is_js_family_file;
use super::module_bindings_first::module_bindings_first;
use super::nodes_in_file_named::nodes_in_file_named;
use super::read_default_export::read_default_export;
use super::stated_default::StatedDefault;
use crate::context::ResolutionContext;
use ::shared::Node;
use ::shared::NodeKind;

fn head_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?m)^[ \t]*export\s+default\s+").expect("static pattern"))
}

const DECLARATION_KINDS: [NodeKind; 3] = [NodeKind::Function, NodeKind::Class, NodeKind::Component];

fn line_at(code: &str, offset: usize) -> u32 {
    code[..offset].bytes().filter(|b| *b == b'\n').count() as u32 + 1
}

/// What `file`'s own `export default` statement exports. The statement says it outright where the export flags can
/// only guess:
/// - `export default function Vans() {...}` / `export default class Store`: the declaration the statement writes,
///   found by position (a data-router page exports its `loader` above it).
/// - `export default Home`: the binding it names, exported at its declaration or not: of the file's nodes of that name
///   whose kind is in `BINDING_KINDS`, earliest (by line, then column) first, the module's own binding ahead of an
///   object's member of the same name (`module_bindings_first`; import-resolver.ts:253-255 at 4fdda779).
/// - `export default function () {...}`, `class {...}`, `() => ...`: anonymous.
/// Anything else is `Unstated`. Comments are blanked first. Strings are not masked: a statement must name a node of
/// the file, so one only written as text in a template names none, and of several statements one that does wins.
pub fn stated_default_export(file: &str, ctx: &dyn ResolutionContext) -> StatedDefault {
    let Some(source) = ctx
        .read_file(file)
        .filter(|s| is_js_family_file(file) && s.contains("export") && s.contains("default"))
    else {
        return StatedDefault::Unstated;
    };
    let code = blank_js_comments(&source);
    let mut stated: Option<StatedDefault> = None;
    for head in head_re().find_iter(&code) {
        let value = read_default_export(&code, head.end());
        if value == Some(DefaultValue::Anonymous) {
            stated.get_or_insert(StatedDefault::Anonymous);
            continue;
        }
        stated.get_or_insert(StatedDefault::Unstated);
        let Some(DefaultValue::Named {
            name,
            name_at,
            declared,
        }) = value
        else {
            continue;
        };
        let named = nodes_in_file_named(file, &name, ctx);
        // A declaration starts on the statement's line, or on its name's when the statement breaks before it.
        let (from, to) = (line_at(&code, head.start()), line_at(&code, name_at));
        let node = if declared {
            named.into_iter().find(|n| {
                DECLARATION_KINDS.contains(&n.kind) && n.start_line >= from && n.start_line <= to
            })
        } else {
            let mut bound: Vec<Node> = named
                .into_iter()
                .filter(|n| BINDING_KINDS.contains(&n.kind))
                .collect();
            bound.sort_by_key(|n| (n.start_line, n.start_column));
            module_bindings_first(file, bound).into_iter().next()
        };
        if let Some(node) = node {
            return StatedDefault::Node(node);
        }
    }
    stated.unwrap_or(StatedDefault::Unstated)
}

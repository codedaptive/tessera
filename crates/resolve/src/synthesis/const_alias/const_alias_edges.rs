//! `const_alias_edges`: the const-alias synthesis pass, the fork's `constAliasEdges` (4fdda779
//! const-alias-synthesizer.ts:256-299, with `initializerOf` :156-172 and `isValue` :230).

use std::collections::HashSet;
use std::sync::OnceLock;

use regex::Regex;

use super::alias_target::alias_target;
use super::aliased_paths::aliased_paths;
use crate::frameworks::object_literal::match_bracket;
use crate::is_js_space::is_js_space;
use crate::synthesis::jsx::is_js_family;
use crate::synthesis::react_component::{declaration_text, initializer_at};
use crate::synthesis::SynthesisGraph;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::shared::{is_generated_file, Edge, EdgeKind, Node, NodeKind, Provenance};
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};

/// What extraction keeps of an initializer in `signature`, before its `...`, in UTF-16 units (fork :59).
const SIGNATURE_CHARS: usize = 100;

/// The fork's `OPENS_AS_CALL` (:68): `createIcon(`, `nls.localize(`, `register<State>(`, the paren an initializer's
/// call opens with. `\w` is ASCII and `[[\s\x{FEFF}]&&[^\x{85}]]` is JavaScript's `\s`, as in the fork.
fn opens_as_call_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^[A-Za-z0-9_$.]+(?:<[^(]*>)?[[\s\x{FEFF}]&&[^\x{85}]]*\(").expect("literal regex")
    })
}

/// The fork's `OPENS_AS_NO_NAME` (:65): an initializer that opens as an object, an array, a string, a number or a
/// `new`, which is no name.
fn opens_as_no_name(kept: &str) -> bool {
    kept.starts_with(['{', '[', '\'', '"', '`'])
        || kept.starts_with(|c: char| c.is_ascii_digit())
        || kept.strip_prefix("new").and_then(|rest| rest.chars().next()).is_some_and(is_js_space)
}

/// A module-level value's initializer (fork `initializerOf`, :156-172): what extraction kept in its `= …` signature,
/// or the declaration itself where it kept only the start (an initializer of `SIGNATURE_CHARS` or more ending in
/// `...`). `None` for a member (its qualified name is not its name), no `= ` signature, an initializer that opens as
/// no name, or a cut-off one that opens as a call whose paren the kept text does not close: its arguments are no
/// reason to open the file. The declarator's text opens with its name, so the name's byte length is the offset the
/// fork's UTF-16 `name.length` is, whatever letters it has.
fn initializer_of(value: &Node, ctx: &dyn ResolutionContext) -> Option<String> {
    if value.qualified_name != value.name {
        return None;
    }
    let kept = value.signature.as_deref()?.strip_prefix("= ")?;
    if opens_as_no_name(kept) {
        return None;
    }
    if kept.encode_utf16().count() < SIGNATURE_CHARS || !kept.ends_with("...") {
        return Some(kept.to_string());
    }
    if let Some(call) = opens_as_call_re().find(kept) {
        match_bracket(kept, call.end() - 1)?;
    }
    let code = strip_comments_for_regex(&declaration_text(value, ctx), CommentLang::TypeScript);
    let at = initializer_at(&code, value.name.len())?;
    Some(code[at..].to_string())
}

/// A constant or variable (fork `isValue`, :230).
fn is_value(n: &Node) -> bool {
    matches!(n.kind, NodeKind::Constant | NodeKind::Variable)
}

/// A method, function or component (fork `FN_KINDS`, synth-utils.ts:9).
fn is_fn_kind(n: &Node) -> bool {
    matches!(n.kind, NodeKind::Method | NodeKind::Function | NodeKind::Component)
}

/// Every TypeScript, JavaScript, TSX and JSX constant and variable, both kinds together in file path, start line and
/// id order: the fork's `iterateNodesByKindIn(['constant', 'variable'], …)` (queries.ts:1738-1748, one query `ORDER
/// BY file_path, start_line, id`). `nodes_of_kind` orders each kind that way, so the two lists are merged by it.
fn aliases(graph: &dyn SynthesisGraph) -> Vec<Node> {
    let mut nodes: Vec<Node> = [NodeKind::Constant, NodeKind::Variable]
        .into_iter()
        .flat_map(|kind| graph.nodes_of_kind(kind))
        .filter(|n| is_js_family(n.language))
        .collect();
    nodes.sort_by(|a, b| (&a.file_path, a.start_line, &a.id).cmp(&(&b.file_path, b.start_line, &b.id)));
    nodes
}

/// A module-level value that hands a function on (`export const extname = isWin ? win32.extname : posix.extname`,
/// `const $ = dom.$`) is linked to each function or value its initializer names (`aliased_paths`) that reaches a
/// real binding (`alias_target`): a heuristic `calls` edge from the value at its line, `synthesizedBy:
/// "const-alias"`, `via` the name as written and `registeredAt` `<file>:<line>`. A value in a generated file links
/// nothing. A value another one names counts only once it reaches a function, through any chain of values; a link to
/// a value that never does is dropped. Edges follow the values' file and line order, then the initializer's names.
pub fn const_alias_edges(graph: &dyn SynthesisGraph, ctx: &dyn ResolutionContext) -> Vec<Edge> {
    let imports = JsImportResolver::new();
    let mut named: Vec<(Node, Vec<(Node, String)>)> = Vec::new();
    for alias in aliases(graph) {
        let paths = initializer_of(&alias, ctx).map(|i| aliased_paths(&i)).unwrap_or_default();
        if paths.is_empty() || is_generated_file(&alias.file_path) {
            continue;
        }
        let links: Vec<(Node, String)> = paths
            .into_iter()
            .filter_map(|via| {
                alias_target(&via, &alias, ctx, &imports)
                    .filter(|t| t.id != alias.id && (is_fn_kind(t) || is_value(t)))
                    .map(|t| (t, via))
            })
            .collect();
        if !links.is_empty() {
            named.push((alias, links));
        }
    }

    let mut live: HashSet<&str> = HashSet::new();
    let mut grew = true;
    while grew {
        grew = false;
        for (alias, links) in &named {
            if !live.contains(alias.id.as_str())
                && links.iter().any(|(t, _)| !is_value(t) || live.contains(t.id.as_str()))
            {
                live.insert(&alias.id);
                grew = true;
            }
        }
    }

    let mut edges = Vec::new();
    for (alias, links) in &named {
        for (target, via) in links {
            if is_value(target) && !live.contains(target.id.as_str()) {
                continue;
            }
            edges.push(Edge {
                source: alias.id.clone(),
                target: target.id.clone(),
                kind: EdgeKind::Calls,
                line: Some(alias.start_line),
                column: None,
                provenance: Some(Provenance::Heuristic),
                metadata: Some(serde_json::Map::from_iter([
                    ("synthesizedBy".into(), "const-alias".into()),
                    ("via".into(), via.as_str().into()),
                    ("registeredAt".into(), format!("{}:{}", alias.file_path, alias.start_line).into()),
                ])),
            });
        }
    }
    edges
}

//! `is_vb_value_bound`: whether a VB.NET name is bound as a value where a reference reads it.

use std::collections::HashSet;
use std::sync::LazyLock;

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{Language, Node, NodeKind};
use regex::Regex;

use super::is_vb_module;

/// The kinds of member a name can read as a value, or run: the fork's `VB_VALUE_KINDS` and `method`
/// (vbnet-receivers.ts:1031).
const VALUE_KINDS: [NodeKind; 5] = [
    NodeKind::Field,
    NodeKind::Property,
    NodeKind::Constant,
    NodeKind::Variable,
    NodeKind::Method,
];

/// How many supertypes the walk up from a type around the read visits at most; a cycle in recorded supertypes ends it.
const SUPERTYPE_LIMIT: usize = 64;

/// A name declared `Name As` (a parameter, `Dim Name As`, `Catch Name As`), with array bounds allowed between.
static AS_BINDING: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)(?:^|[^\w.\]])\[?(\w+)\]?\s*(?:\([^()]*\)\s*)?As\b").ok());

/// The declarators of a `Dim`, `Static` or `Const` statement, up to its first `=`.
static DECLARATION: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?i)\b(?:Dim|Static|Const)\s+([^=']*)").ok());

/// A name a `For`, `For Each`, `Catch`, `Using`, `From` or `Let` binds.
static KEYWORD_BINDING: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:For\s+Each|For|Catch|Using|From|Let)\s+\[?(\w+)\]?").ok()
});

/// Whether `head` is bound as a value at `r`, so that `head.Member` reads through that value, not through a type
/// named `head` (fork `receiverType`, vbnet-receivers.ts:1185, from `localBinding` :406 and `memberAround` :1031).
/// True on any of: (a) a binding of `head` (case aside) in the reading node's lines from its start line to the
/// reference's; (b) a field, property, constant, variable or method named `head` (case aside) declared in a VB.NET
/// class, structure or interface of the reference's file whose lines enclose it, or in any part of one, or in a
/// supertype of one, transitively (`typesAround` :423, `ancestry` :575, `membersNamed` :472); (c) a node of those
/// kinds named exactly `head` whose owner is a `Module` by `is_vb_module`. Any hit declines, so it errs on the side of
/// leaving the read unresolved.
pub(crate) fn is_vb_value_bound(
    head: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> bool {
    bound_locally(head, r, ctx) || bound_in_types_around(head, r, ctx) || bound_in_module(head, ctx)
}

fn bound_locally(head: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    let (Some(from), Some(text)) = (
        ctx.get_node_by_id(&r.from_node_id),
        ctx.read_file(&r.file_path),
    ) else {
        return false;
    };
    let first = from.start_line.saturating_sub(1) as usize;
    let count = (r.line as usize).saturating_sub(first);
    let wanted = head.to_lowercase();
    let is_head = |name: &str| name.trim_matches(['[', ']']).to_lowercase() == wanted;
    text.lines().skip(first).take(count).any(|line| {
        let by = |re: &LazyLock<Option<Regex>>| {
            re.as_ref()
                .is_some_and(|re| re.captures_iter(line).any(|c| is_head(&c[1])))
        };
        by(&AS_BINDING) || by(&KEYWORD_BINDING) || declares(line, &is_head)
    })
}

/// Whether a `Dim`, `Static` or `Const` statement on `line` declares a name `is_head` accepts: each comma-separated
/// declarator's leading word is its name.
fn declares(line: &str, is_head: &dyn Fn(&str) -> bool) -> bool {
    DECLARATION.as_ref().is_some_and(|re| {
        re.captures_iter(line).any(|c| {
            c[1].split(',').any(|declarator| {
                declarator
                    .split(|ch: char| ch.is_whitespace() || ch == '(')
                    .find(|word| !word.is_empty())
                    .is_some_and(is_head)
            })
        })
    })
}

fn bound_in_types_around(head: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    let mut seen = HashSet::new();
    let mut pending: Vec<Node> = ctx
        .get_nodes_in_file(&r.file_path)
        .into_iter()
        .filter(|n| {
            n.language == Language::Vbnet
                && matches!(
                    n.kind,
                    NodeKind::Class | NodeKind::Struct | NodeKind::Interface
                )
                && n.start_line <= r.line
                && n.end_line >= r.line
        })
        .collect();
    while let Some(owner) = pending.pop() {
        if !seen.insert(owner.id.clone()) || seen.len() > SUPERTYPE_LIMIT {
            continue;
        }
        if declares_member(&owner, head, ctx) {
            return true;
        }
        pending.extend(ctx.get_supertype_nodes(&owner.id));
    }
    false
}

/// Whether `owner`, in any part of it (the nodes of its qualified name, case aside, and of its name), declares a
/// value member named `head`, case aside.
fn declares_member(owner: &Node, head: &str, ctx: &dyn ResolutionContext) -> bool {
    let own = owner.qualified_name.to_lowercase();
    let wanted = format!("{own}::{}", head.to_lowercase());
    let mut files = vec![owner.file_path.clone()];
    for part in ctx.get_nodes_by_name(&owner.name) {
        if part.qualified_name.to_lowercase() == own && !files.contains(&part.file_path) {
            files.push(part.file_path);
        }
    }
    files
        .iter()
        .flat_map(|file| ctx.get_nodes_in_file(file))
        .any(|n| VALUE_KINDS.contains(&n.kind) && n.qualified_name.to_lowercase() == wanted)
}

fn bound_in_module(head: &str, ctx: &dyn ResolutionContext) -> bool {
    ctx.get_nodes_by_name(head).iter().any(|n| {
        n.language == Language::Vbnet
            && VALUE_KINDS.contains(&n.kind)
            && n.qualified_name
                .rsplit_once("::")
                .is_some_and(|(parent, _)| is_vb_module(parent, ctx))
    })
}

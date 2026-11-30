//! `cpp_method_of`: a C++ class's method of one name, its own or the nearest base's.

use std::cmp::Ordering;
use std::collections::HashSet;

use super::super::cpp_base_memo::CppBaseMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{Language, Node, NodeKind};

/// How many base classes deep a method is looked for (fork `cppMethodOf`'s `depth >= 4`, name-matcher.ts:18696).
const MAX_BASE_DEPTH: usize = 4;

/// Of two of one method's nodes, the one picked first: in the call's `file`, then a definition (a signature not
/// ending in `;`) before a declaration, then the earlier file path and start line.
fn pick_order(a: &Node, b: &Node, file: &str) -> Ordering {
    let key = |n: &Node| {
        let declaration = n.signature.as_deref().is_some_and(|s| s.trim_end().ends_with(';'));
        (n.file_path != file, declaration)
    };
    key(a)
        .cmp(&key(b))
        .then_with(|| a.file_path.cmp(&b.file_path))
        .then_with(|| a.start_line.cmp(&b.start_line))
}

/// `cls`'s own C or C++ method `name`, by `pick_order` when it has several.
fn own_method(cls: &str, name: &str, file: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    ctx.get_nodes_by_qualified_name(&format!("{cls}::{name}"))
        .into_iter()
        .filter(|n| matches!(n.kind, NodeKind::Method) && matches!(n.language, Language::Cpp | Language::C))
        .min_by(|a, b| pick_order(a, b, file))
}

fn inherited(
    cls: &str,
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    bases: &CppBaseMemo,
    depth: usize,
    seen: &mut HashSet<String>,
) -> Option<Node> {
    let own = own_method(cls, name, &r.file_path, ctx);
    if own.is_some() || depth >= MAX_BASE_DEPTH {
        return own;
    }
    seen.insert(cls.to_owned());
    for base in bases.bases(cls, ctx).iter() {
        if seen.contains(base) {
            continue;
        }
        if let Some(found) = inherited(base, name, r, ctx, bases, depth + 1, seen) {
            return Some(found);
        }
    }
    None
}

/// The method `name` of the C++ class `cls` (a qualified name): its own `cls::name` method node, of several (overloads,
/// or a declaration and its out-of-line definition) the one in the call's file `r.file_path`, then a definition
/// before a declaration, then the earliest by file path and start line; else the nearest one of a class it derives
/// from, depth first in the order its base clauses write them, at most `MAX_BASE_DEPTH` bases deep and each class
/// once (fork `cppMethodOf`, name-matcher.ts:18674-18706).
/// The fork's overload pick by the call's arguments (`cppOverloadFor`), its specialization pools and its namesake-class
/// narrowing are not ported.
pub(super) fn cpp_method_of(
    cls: &str,
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    bases: &CppBaseMemo,
) -> Option<Node> {
    inherited(cls, name, r, ctx, bases, 0, &mut HashSet::new())
}

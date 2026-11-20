//! `declaration_node`: the declaration a C or C++ type name found by lookup stands for.

use super::pick::pick;
use ::shared::{Node, NodeKind};

/// The one of `all` (every C/C++ type declared under one qualified name) that code at `line` of `file` means
/// (fork `declarationNode`, cpp-supertypes.ts:398-418); None when it cannot be told here. Of the declarations `seen`
/// (`visible`), the nearest one above `line` in `file` is the one in force (the `#if` arms of one type, a template's
/// specializations); else any in `file`; else those `seen` when they are all in one file. Another file that includes
/// this one could decide among several, and the fork's includer step is not ported: undecided. A definition beats an
/// alias of its name, and an alias whose name some other file defines is left undecided for the same reason.
pub(super) fn declaration_node(
    all: &[Node],
    file: &str,
    line: u32,
    visible: impl Fn(&Node) -> bool,
) -> Option<Node> {
    if all.len() <= 1 {
        return all.first().cloned();
    }
    let seen: Vec<&Node> = all.iter().filter(|n| visible(n)).collect();
    let own: Vec<&Node> = seen.iter().copied().filter(|n| n.file_path == file).collect();
    let nearest_above = own
        .iter()
        .copied()
        .filter(|n| n.start_line <= line)
        .min_by_key(|n| std::cmp::Reverse(n.start_line));
    let included: Vec<&Node> = match nearest_above {
        Some(n) => vec![n],
        None if !own.is_empty() => own,
        None if seen.first().is_some_and(|f| seen.iter().all(|n| n.file_path == f.file_path)) => seen,
        None => return None,
    };
    let defined: Vec<&Node> = included.iter().copied().filter(|n| n.kind != NodeKind::TypeAlias).collect();
    let found = pick(if defined.is_empty() { &included } else { &defined }, file)?;
    let defined_elsewhere = found.kind == NodeKind::TypeAlias
        && all.iter().any(|n| n.kind != NodeKind::TypeAlias && n.file_path != found.file_path);
    (!defined_elsewhere).then(|| found.clone())
}

//! `dart_library_pick`: of same-named top-level Dart declarations, the one the call's library holds.

use super::dart_library_files::dart_library_files;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;

/// Of `nodes`, the one the library of `r`'s file holds (fork `dartLibraryPick`, `name-matcher.ts:5935-5942`): one in
/// its own file first, then the only one in another file of its library (`dart_library_files`, a `part`:
/// riverpod_generator's `depFamilyProvider` in `missing_dependencies.g.dart`), else the only node there is; `None`
/// when that leaves several or none.
pub(crate) fn dart_library_pick(
    nodes: &[Node],
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<Node> {
    if let Some(own) = nodes.iter().find(|n| n.file_path == r.file_path) {
        return Some(own.clone());
    }
    let library = dart_library_files(&r.file_path, ctx, memo);
    let shared: Vec<&Node> = nodes.iter().filter(|n| library.contains(&n.file_path)).collect();
    match (shared.as_slice(), nodes) {
        ([one], _) => Some((*one).clone()),
        (_, [only]) => Some(only.clone()),
        _ => None,
    }
}

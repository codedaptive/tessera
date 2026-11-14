//! `is_in_go_qualifier_package`: whether a Go candidate sits in the package the reference's qualifier imports.

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{EdgeKind, Node, NodeKind, ReferenceKind};

use super::{go_package_dir, go_ref_qualification, GoMemo};

/// Whether `candidate` is in the project directory the import qualifying `r` maps to: `store.Manager` names only the
/// `Manager` of the package `store` imports, never a same-named symbol elsewhere (fork `isInGoQualifierPackage`,
/// `src/resolution/name-matcher.ts:3288-3297`, with `goRefQualifier` at `:3156-3158`). True for a name written
/// without an import qualifier, for an import no project module maps, and for a method reached by a call or a
/// method value: a package holds no methods, so that qualifier is a variable shadowing the import.
pub(crate) fn is_in_go_qualifier_package(
    candidate: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &GoMemo,
) -> bool {
    let call_like = matches!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Calls) | ReferenceKind::FunctionRef);
    if candidate.kind == NodeKind::Method && call_like {
        return true;
    }
    let Some(imported) = go_ref_qualification(r, ctx, memo).imported else {
        return true;
    };
    memo.packages
        .package_dir(ctx, &imported.source, &r.file_path)
        .is_none_or(|pkg_dir| go_package_dir(&candidate.file_path) == pkg_dir)
}

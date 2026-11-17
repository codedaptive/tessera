//! `is_go_name_visible`: whether a Go declaration can be named bare from a reference's file.

use crate::driver::go::{go_package_dir, GoMemo};
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;
use ::shared::NodeKind;

/// Go exports a name by its first letter being an ASCII capital (the fork's `/^[A-Z]/`).
fn is_exported(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_uppercase())
}

/// From another directory, only an exported name is visible (fork `src/resolution/name-matcher.ts:4141`). In the
/// same directory: the same file, a type member (reached through a receiver; the fork's `TYPE_MEMBER_KINDS`,
/// `src/resolution/name-matcher.ts:13672`) and a dotted reference pass (`:4142`), as do two files whose `package`
/// clauses match or are unknown (`:4143-4145`). Two packages in one directory (`a` and `a_test`) see each other's
/// exported names only through the reference file's dot import of that directory (`:4146`).
pub(crate) fn is_go_name_visible(
    candidate: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> bool {
    let dir = go_package_dir(&candidate.file_path);
    if dir != go_package_dir(&r.file_path) {
        return is_exported(&candidate.name);
    }
    if candidate.file_path == r.file_path
        || matches!(
            candidate.kind,
            NodeKind::Method | NodeKind::Property | NodeKind::Field | NodeKind::EnumMember
        )
        || r.reference_name.contains('.')
    {
        return true;
    }
    let (Some(own), Some(theirs)) = (
        go.package_clause(ctx, &r.file_path),
        go.package_clause(ctx, &candidate.file_path),
    ) else {
        return true;
    };
    if own == theirs {
        return true;
    }
    is_exported(&candidate.name) && go.packages.dot_imports(ctx, &r.file_path).dirs.contains(&dir)
}

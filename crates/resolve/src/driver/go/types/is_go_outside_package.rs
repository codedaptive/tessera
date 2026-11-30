//! `is_go_outside_package`: whether a name is a Go file's import of a package from outside the project.

use ::resolve_base::context::ResolutionContext;

use super::super::{is_go_outside_import, GoMemo};

/// Whether `name` is `file_path`'s import of a package from outside the project: `context` in
/// `context.WithTimeout(…)` (fork `isGoOutsidePackage`, `src/resolution/name-matcher.ts:3264-3268`). False when no
/// import of the file binds `name`.
pub(crate) fn is_go_outside_package(name: &str, file_path: &str, ctx: &dyn ResolutionContext, go: &GoMemo) -> bool {
    go.packages
        .imports(ctx, file_path)
        .iter()
        .find(|i| i.local_name == name)
        .is_some_and(|i| is_go_outside_import(i, file_path, ctx, go))
}

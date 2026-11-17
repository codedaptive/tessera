//! `python_exact_name_filter`: the Python bare-call candidate filter of exact-name matching.

use std::cell::OnceCell;

use super::super::ExactNameMemo;
use super::fits_bare_python_call;
use super::is_bare_python_call;
use super::is_decorated_fixture;
use super::is_fixture_in_reach;
use super::is_pytest_fixture;
use super::is_python_locally_bound;
use super::is_python_name_imported_from_outside;
use super::is_python_project_module;
use super::plugged_fixture_modules;
use super::python_file_bound_below;
use super::python_memo_from_imports;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_path::build_python_module_index;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;

/// For a bare Python call (`is_bare_python_call`), the candidates it can mean (`fits_bare_python_call`, fork
/// `name-matcher.ts:4661-4669`, applied at `14606`); `None` for any other reference, which gets no Python filter: a call
/// through a receiver chain (`a.b.name(`, the fork's chained branch, `4671-4683`) and `self.name(` / `cls.name(` are
/// not ported.
/// The two per-call facts, whether the name is imported from outside the project and whether the call's function or
/// module binds it, are worked out once per reference, on the first candidate that needs each; whether a candidate is
/// a fixture in reach is asked per candidate. Files are read through `memo`, and its module index, imports and
/// bindings are kept there.
pub(crate) fn python_exact_name_filter<'a>(
    r: &'a UnresolvedRef,
    ctx: &'a dyn ResolutionContext,
    memo: &'a ExactNameMemo,
) -> Option<Box<dyn Fn(&Node) -> bool + 'a>> {
    if !is_bare_python_call(r, ctx, memo) {
        return None;
    }
    let outside = OnceCell::new();
    let bound = OnceCell::new();
    Some(Box::new(move |n: &Node| {
        fits_bare_python_call(
            n,
            &r.file_path,
            || {
                *outside.get_or_init(|| {
                    let imports = python_memo_from_imports(&r.file_path, ctx, memo);
                    is_python_name_imported_from_outside(&r.reference_name, &imports, |module| {
                        is_python_project_module(module, &r.file_path, memo, || build_python_module_index(ctx))
                    })
                })
            },
            || {
                is_fixture_in_reach(
                    n,
                    &r.file_path,
                    || is_pytest_fixture(n, || is_decorated_fixture(n, ctx, memo)),
                    || plugged_fixture_modules(&r.file_path, ctx),
                )
            },
            || {
                *bound.get_or_init(|| {
                    is_python_locally_bound(r, ctx, memo, |func| python_file_bound_below(r, func, ctx, memo))
                })
            },
        )
    }))
}

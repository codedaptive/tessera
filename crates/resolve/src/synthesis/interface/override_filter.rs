//! `override_filter`: which same-named methods override an overloaded base method (4fdda779,
//! override-parameters.ts:37-105).

use std::cell::OnceCell;

use super::compare_parameter_types::compare_parameter_types;
use super::csharp_parameter_types::csharp_parameter_types;
use super::fit::Fit;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::type_parameters::{type_parameters_in_scope, TypeParameterMemo};
use ::shared::{Language, Node};

/// The methods of `methods` that can override `base`, in their order. For a C# base, whose overrides repeat the
/// parameter list of the method they override:
///
/// - those with as many parameters as `base`, never one with another count;
/// - of those, the ones whose parameter types are `base`'s, when there are any;
/// - else the ones whose types can't be told apart from `base`'s (`compare_parameter_types`), and the methods of
///   another language, whose parameters aren't read.
///
/// A method whose own parameters can't be read is kept with those that might match. Every method when `base`'s
/// parameters can't be read, or `base` is no C# method: the fork also filters Java, Kotlin and Scala bases, by their
/// stored signatures, which this port does not read, so those keep every method, as Swift, Rust and the rest do.
pub(super) fn override_filter<'a>(
    base: &Node,
    methods: &[&'a Node],
    ctx: &dyn ResolutionContext,
) -> Vec<&'a Node> {
    let want = (base.language == Language::Csharp)
        .then(|| csharp_parameter_types(base, ctx))
        .flatten();
    let Some(want) = want else {
        return methods.to_vec();
    };
    let scope = OnceCell::new();
    let scope_of = || {
        scope.get_or_init(|| type_parameters_in_scope(base, ctx, &TypeParameterMemo::default()))
    };
    let mut same = Vec::new();
    let mut maybe = Vec::new();
    for &method in methods {
        let have = (method.language == Language::Csharp)
            .then(|| csharp_parameter_types(method, ctx))
            .flatten();
        let Some(have) = have else {
            maybe.push(method);
            continue;
        };
        if have.len() != want.len() {
            continue;
        }
        match compare_parameter_types(&want, &have, &scope_of) {
            Fit::Same => same.push(method),
            Fit::Maybe => maybe.push(method),
            Fit::Differs => {}
        }
    }
    if same.is_empty() {
        maybe
    } else {
        same
    }
}

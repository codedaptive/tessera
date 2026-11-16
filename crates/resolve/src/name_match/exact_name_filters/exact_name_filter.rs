//! `exact_name_filter`: the per-language candidate filters of exact-name matching, as one predicate.

use super::super::csharp_scope::csharp_exact_name_filter;
use super::super::dart_scope::dart_exact_name_filter;
use super::super::java_scope::java_exact_name_filter;
use super::super::scala_scope::scala_exact_name_filter;
use super::super::ExactNameMemo;
use super::fits_bare_python_call;
use super::is_bare_php_call::is_bare_php_call;
use super::is_bare_python_call;
use super::is_bare_r_call::is_bare_r_call;
use super::is_define_constant::is_define_constant;
use super::is_js_family::is_js_family;
use super::is_receiver_less_call::is_receiver_less_call;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

/// Which candidate kinds a call's written shape leaves (fork `name-matcher.ts:14501-14505`, `14608`, `14621-14629`).
/// A language has at most one of them, so at most one applies to a reference.
#[derive(Clone, Copy)]
enum KindRule {
    Any,
    /// A C/C++ call named like a project `#define`: an expansion or a call, never a type (`14539-14545`, `14608`).
    FunctionOrMethod,
    /// A receiver-less JS-family or Go call, or a bare R call, reaches no member of a type (`14501-14502`,
    /// `14621-14625`; R's `isBareRCall`, `4500-4507`).
    NoTypeMember,
    /// A bare PHP call is a function call (`14504`, `14626-14627`).
    Function,
    /// A bare Lua/Luau call reaches no table method (`14505`, `14628-14629`).
    NoMethod,
}

impl KindRule {
    /// The rule for `r`, read once per reference; `same_name` is every node named like it, before any filter.
    fn of(r: &UnresolvedRef, ctx: &dyn ResolutionContext, same_name: &[Node], memo: &ExactNameMemo) -> Self {
        if r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
            return Self::Any;
        }
        match r.language {
            Language::C | Language::Cpp if same_name.iter().any(is_define_constant) => Self::FunctionOrMethod,
            Language::Php if is_bare_php_call(r, ctx, memo) => Self::Function,
            Language::Lua | Language::Luau if is_lua_name(&r.reference_name) => Self::NoMethod,
            Language::R if is_bare_r_call(r, ctx, memo) => Self::NoTypeMember,
            language
                if (language == Language::Go || is_js_family(language)) && is_receiver_less_call(r, ctx, memo) =>
            {
                Self::NoTypeMember
            }
            _ => Self::Any,
        }
    }

    fn admits(self, kind: NodeKind) -> bool {
        match self {
            Self::Any => true,
            Self::FunctionOrMethod => matches!(kind, NodeKind::Function | NodeKind::Method),
            // Fork `TYPE_MEMBER_KINDS` (`name-matcher.ts:13672`).
            Self::NoTypeMember => {
                !matches!(kind, NodeKind::Method | NodeKind::Property | NodeKind::Field | NodeKind::EnumMember)
            }
            Self::Function => kind == NodeKind::Function,
            Self::NoMethod => kind != NodeKind::Method,
        }
    }
}

/// The fork's `^[A-Za-z_]\w*$`.
fn is_lua_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The candidates `r` may keep in exact-name matching by its language's rules: the call-shape kind rules above, and
/// the Java, Scala, Dart and C# (with Razor's type arity) scope filters, and Python's bare-call filter
/// (`fits_bare_python_call`, fork `name-matcher.ts:14549`, `14606`). Every per-reference fact (the define namesake,
/// the source line, whether a Python call is bare) is read here, once; the returned predicate judges each candidate on
/// those facts. Files are read through `memo`, the resolver's, so each is read once per resolver. `same_name` is
/// `ctx.get_nodes_by_name` of `r`'s name, before any filter, as the fork's `sameName` (`name-matcher.ts:14536-14538`).
/// Python's filter covers bare calls only: a call through a receiver chain (`a.b.name(`, the fork's chained branch,
/// `4671-4683`) and `self.name(` / `cls.name(` get no Python filter.
pub(crate) fn exact_name_filter<'a>(
    r: &'a UnresolvedRef,
    ctx: &'a dyn ResolutionContext,
    same_name: &[Node],
    memo: &'a ExactNameMemo,
) -> impl Fn(&Node) -> bool + 'a {
    let kinds = KindRule::of(r, ctx, same_name, memo);
    let bare_python = is_bare_python_call(r, ctx, memo);
    let by_language: Vec<_> = [
        java_exact_name_filter(r, ctx, memo),
        scala_exact_name_filter(r, ctx, memo),
        dart_exact_name_filter(r, ctx, memo),
        csharp_exact_name_filter(r, ctx, memo),
    ]
    .into_iter()
    .flatten()
    .collect();
    move |n: &Node| {
        kinds.admits(n.kind)
            && by_language.iter().all(|admits| admits(n))
            && (!bare_python || fits_bare_python_call(n, r, ctx, memo))
    }
}

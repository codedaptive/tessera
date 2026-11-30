//! `match_cpp_constructor`: the constructor a C++ local object's construction runs.

use std::collections::HashMap;
use std::sync::LazyLock;

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{EdgeKind, Language, Node, NodeKind, ReferenceKind};
use regex::Regex;

/// The reference name the extractor writes for a construction: `ns::T::T/<arity>` (fork `CONSTRUCTOR_REF`,
/// cpp-constructor.ts:24).
static CONSTRUCTOR_REF: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^(.*)::([^:]+)/(\d+)$").ok());
static INITIALIZER_LIST: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)initializer_list(?-u:\b)").ok());
/// A comparison in a default argument, which reads like a `=` default or a template bracket (cpp-constructor.ts:64).
static COMPARISON: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"[<>]=|==|!=").ok());
/// A parameter's type followed by its name (cpp-constructor.ts:71).
static NAMED_PARAMETER: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(.*[\s*&>])([A-Za-z_][A-Za-z0-9_]*)$").ok());
/// Words a parameter's last token can be that are part of its type, not its name (cpp-constructor.ts:72).
static TYPE_WORD: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^(?:void|bool|char|short|int|long|float|double|signed|unsigned|const|volatile)$").ok()
});
static QUALIFIER_ONLY: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"^(?:const|volatile|struct|class|enum)\s*$").ok());

/// The argument counts one overload admits, `max` `usize::MAX` for a variadic one, and its parameter-type key.
struct Shape {
    min: usize,
    max: usize,
    key: String,
}

/// `text` split at its top-level commas, outside brackets and quotes; `None` when they do not close.
fn top_level_parts(text: &str) -> Option<Vec<&str>> {
    let (mut parts, mut start, mut depth, mut quote, mut escaped) = (Vec::new(), 0, 0i32, None, false);
    for (i, c) in text.char_indices() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '"' | '\'' => quote = Some(c),
            '(' | '<' | '[' | '{' => depth += 1,
            ')' | '>' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&text[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    (depth == 0 && quote.is_none()).then(|| {
        parts.push(&text[start..]);
        parts
    })
}

/// A parameter's type as the overload key spells it: its default and its name dropped, whitespace removed.
fn parameter_type(part: &str) -> Option<String> {
    let ty = part.split('=').next().unwrap_or_default().trim();
    let ty = match NAMED_PARAMETER.as_ref()?.captures(ty) {
        Some(c) if !TYPE_WORD.as_ref()?.is_match(&c[2]) && !QUALIFIER_ONLY.as_ref()?.is_match(&c[1]) => {
            c.get(1).map_or(ty, |m| m.as_str())
        }
        _ => ty,
    };
    Some(ty.split_whitespace().collect())
}

/// The shape of a `(params)` signature, `None` when it cannot be read (fork `constructorShape`,
/// cpp-constructor.ts:31-81).
fn constructor_shape(signature: Option<&str>) -> Option<Shape> {
    let signature = signature?;
    let text = signature.strip_suffix(';').unwrap_or(signature);
    let text = text.strip_prefix('(')?.strip_suffix(')')?.trim();
    if text.is_empty() || text == "void" {
        return Some(Shape { min: 0, max: 0, key: String::new() });
    }
    let parts = top_level_parts(text)?;
    let comparison = COMPARISON.as_ref()?;
    if parts.iter().any(|p| comparison.is_match(p)) {
        return None;
    }
    let types = parts.iter().map(|p| parameter_type(p)).collect::<Option<Vec<_>>>()?;
    let variadic = parts.iter().any(|p| p.contains("..."));
    Some(Shape {
        key: types.join(","),
        min: parts.iter().filter(|p| !p.contains('=') && !p.contains("...")).count(),
        max: if variadic { usize::MAX } else { parts.len() },
    })
}

/// Of the constructors of the class `qualified`, the one target an `argc`-argument construction runs, or `None`.
fn pick_constructor(qualified: &str, name: &str, argc: usize, ctx: &dyn ResolutionContext) -> Option<Node> {
    let full = format!("{qualified}::{name}");
    let constructors: Vec<Node> = ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(|n| matches!(n.language, Language::Cpp) && matches!(n.kind, NodeKind::Method) && n.qualified_name == full)
        .collect();
    let list = INITIALIZER_LIST.as_ref()?;
    if constructors.iter().any(|n| list.is_match(n.signature.as_deref().unwrap_or_default())) {
        return None;
    }
    let mut order: Vec<String> = Vec::new();
    let mut overloads: HashMap<String, (Vec<Node>, usize, usize)> = HashMap::new();
    for node in constructors {
        let shape = constructor_shape(node.signature.as_deref())?;
        match overloads.get_mut(&shape.key) {
            Some(prior) => {
                prior.1 = prior.1.min(shape.min);
                prior.0.push(node);
            }
            None => {
                order.push(shape.key.clone());
                overloads.insert(shape.key, (vec![node], shape.min, shape.max));
            }
        }
    }
    let mut admitting = order.iter().filter_map(|k| overloads.remove(k)).filter(|o| o.1 <= argc && argc <= o.2);
    let (nodes, ..) = admitting.next()?;
    if admitting.next().is_some() {
        return None;
    }
    let is_definition = |n: &Node| !n.signature.as_deref().is_some_and(|s| s.ends_with(';'));
    let definitions: Vec<&Node> = nodes.iter().filter(|n| is_definition(n)).collect();
    let targets = if definitions.is_empty() { nodes.iter().collect() } else { definitions };
    (targets.len() == 1).then(|| targets[0].clone())
}

/// The constructor a C++ construction reference `ns::T::T/<arity>` runs (fork `isCppConstructorRef` and
/// `matchCppConstructor`, cpp-constructor.ts:26-28 and 83-141). `None` when `r` is not one (not C++, not `calls`, or
/// another name); else `Some` of the answer: the type is looked for in the caller's lexical scopes, innermost first,
/// then the bare type alone (the only try for `::T`); the first that is a C++ class, struct or union decides. Its constructors
/// `{qualified}::{name}` are merged into overloads by parameter types (a declaration and its definition are one), and
/// exactly one must admit the arity, its definition preferred, one target left: confidence 0.9 by qualified name.
/// `Some(None)` when the name is not the type's last segment, no C++ class, struct or union of the type is found, or
/// `pick_constructor` yields none (an overload takes an `initializer_list`, a signature cannot be read, or no one
/// target is left). A type named through a `typedef` or `using` alias finds no class here (`resolveCppAliasedType` is
/// not ported).
pub(super) fn match_cpp_constructor(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Option<ResolvedRef>> {
    if !matches!(r.language, Language::Cpp) || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
        return None;
    }
    let found = CONSTRUCTOR_REF.as_ref()?.captures(&r.reference_name)?;
    let (raw_type, ctor_name) = (found.get(1)?.as_str(), found.get(2)?.as_str());
    let argc = found[3].parse().unwrap_or(usize::MAX);
    let ty = raw_type.strip_prefix("::").unwrap_or(raw_type);
    if ty.rsplit("::").next() != Some(ctor_name) {
        return Some(None);
    }
    let caller = if raw_type.starts_with("::") { None } else { ctx.get_node_by_id(&r.from_node_id) };
    let scopes: Vec<&str> = caller.as_ref().map(|c| c.qualified_name.split("::").collect()).unwrap_or_default();
    let mut candidates: Vec<String> = (1..=scopes.len()).rev().map(|i| format!("{}::{ty}", scopes[..i].join("::"))).collect();
    candidates.push(ty.to_owned());
    let is_owner = |n: &Node| {
        matches!(n.language, Language::Cpp) && matches!(n.kind, NodeKind::Class | NodeKind::Struct | NodeKind::Union)
    };
    let Some(qualified) = candidates.iter().find(|q| ctx.get_nodes_by_qualified_name(q).iter().any(is_owner)) else {
        return Some(None);
    };
    Some(pick_constructor(qualified, ctor_name, argc, ctx).map(|n| ResolvedRef::new(r, &n.id, 0.9, ResolvedBy::QualifiedName)))
}

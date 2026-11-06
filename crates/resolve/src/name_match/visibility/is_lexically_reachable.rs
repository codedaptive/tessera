//! `is_lexically_reachable`: can a reference reach a declaration by its scope?

use super::lexical_scope_of::lexical_scope_of;
use super::local_declaration_scope::local_declaration_scope;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// Types a function body can declare for itself (fork `LOCAL_TYPE_KINDS`).
fn is_local_type_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Class
            | NodeKind::Struct
            | NodeKind::Enum
            | NodeKind::Interface
            | NodeKind::Trait
            | NodeKind::TypeAlias
    )
}

/// Whether the reference is where the candidate's scope lets it be named (fork `isLexicallyReachable`): a variable or
/// constant local to a function body (`local_declaration_scope`) only from inside that body; a function, method or
/// type declared inside a function (`lexical_scope_of`) only from inside it, so `join(…)` in one function never binds
/// a `join` another function nests. Everything else, and anything C or C++ (whose nesting is an artifact), is
/// reachable. The fork's JS object-literal rules (`isObjectMemberReachableByName`, path holders) come with resolve-js-ts.
pub(crate) fn is_lexically_reachable(
    candidate: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> bool {
    let within = |(start, end): (u32, u32)| {
        r.file_path == candidate.file_path && r.line >= start && r.line <= end
    };
    let scala_field = candidate.kind == NodeKind::Field && candidate.language == Language::Scala;
    if matches!(candidate.kind, NodeKind::Variable | NodeKind::Constant) || scala_field {
        return local_declaration_scope(candidate, ctx).is_none_or(within);
    }
    if !matches!(candidate.kind, NodeKind::Function | NodeKind::Method)
        && !is_local_type_kind(candidate.kind)
    {
        return true;
    }
    if matches!(candidate.language, Language::C | Language::Cpp) {
        return true;
    }
    lexical_scope_of(candidate, ctx).is_none_or(within)
}

//! `match_ts_this_field_call`: resolve a TS/JS call on a field of the caller's own class.

use super::ts_field_read::TsFieldRead;
use super::ts_field_through_bases::ts_field_through_bases;
use super::ts_method_up_chain::ts_method_up_chain;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::{same_language_family, ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{Node, NodeKind};

/// The confidence and strategy of a this-field call (fork `tsFieldCall`, `name-matcher.ts:30993`, its answer at
/// :31041 through `tsKnownTypeCall` :30716).
const CONFIDENCE: f64 = 0.85;

/// The type the field is declared with and the class that declares it. The owners are the classes and components
/// named by the last `::` segment before the caller's own name, in the reference's file and language family, in index
/// order (fork `matchTsThisFieldCall`, `name-matcher.ts:30821-30853`, the calling class's own declaration); each is
/// read with its bases (`ts_field_through_bases`) and the first that declares the field decides. An owner whose
/// nearest declaration this port does not read (`TsFieldRead::Unhandled`) yields nothing, and the next owner is read.
fn field_type(
    field: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> Option<(String, Node)> {
    let caller = ctx.get_node_by_id(&r.from_node_id)?;
    let cut = caller.qualified_name.rfind("::").filter(|&cut| cut > 0)?;
    let owner = caller.qualified_name[..cut].rsplit("::").next().filter(|o| !o.is_empty())?;
    ctx.get_nodes_by_name(owner)
        .into_iter()
        .filter(|n| matches!(n.kind, NodeKind::Class | NodeKind::Component))
        .filter(|n| same_language_family(n.language, r.language) && n.file_path == r.file_path)
        .find_map(|cls| match ts_field_through_bases(&cls, field, r, ctx, imports, 0)? {
            (TsFieldRead::Type(type_name), declaring) => Some((type_name, declaring)),
            (TsFieldRead::Unhandled, _) => None,
        })
}

/// The method `method` on the type of `this.<field>`, the caller's class's field or one a class it extends declares,
/// for a TS/JS call written `this.<field>.<method>()` (fork `matchTsThisFieldCall`, `name-matcher.ts:30821-30881`),
/// at 0.85 as an instance method. The type is the one the field's nearest declaration names (`field_type`): it must
/// be a plain name starting with an uppercase letter (fork `tsFieldCall` :31014-31015) and a class or interface the
/// declaring class's file declares (:31028-31030,31041, `tsKnownTypeCall` :30699-30718 through `tsTypeDeclaredIn`
/// :30513), and the method that type's own or its nearest supertype's (`ts_method_up_chain`); bases and supertypes
/// are found through `imports`, the run's import resolver. A field type the declaring file imports is not followed
/// (fork `tsImportedTypeFile`, `name-matcher.ts:31031`, the file it picks used at :31041): the type must be declared
/// in the declaring class's own file. Every other path is None, never a fallback: an empty or dotted
/// field, a private `#f` or element `f[]` field (the shapes fork `name-matcher.ts:24448-24459` sends here, which this
/// port does not read), a caller outside a class, an owner declared only in another file, a field this port cannot
/// read, a qualified or lowercase type, a type its declaring file does not declare, or a method no type up the chain
/// declares.
pub(crate) fn match_ts_this_field_call(
    field: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    // Fork :30828 declines an empty or dotted field. `ts_field_on_line` matches neither, nor `next[]`, so of these
    // declines only `#` changes an answer; the rest keep the fork's early exit.
    if field.is_empty() || field.contains(['.', '#', '[']) {
        return None;
    }
    let (type_name, declaring) = field_type(field, r, ctx, imports)?;
    if type_name.contains('.') || !type_name.starts_with(|c: char| c.is_ascii_uppercase()) {
        return None;
    }
    let declared = ctx
        .get_nodes_in_file(&declaring.file_path)
        .into_iter()
        .find(|n| n.name == type_name && matches!(n.kind, NodeKind::Class | NodeKind::Interface))?;
    let found = ts_method_up_chain(&declared, method, r, ctx, imports, 0)?;
    Some(ResolvedRef::new(r, &found.id, CONFIDENCE, ResolvedBy::InstanceMethod))
}

//! `ts_field_through_bases`: a TS/JS field's declaration on a class or the nearest class it extends.

use super::ts_base_walk_depth::TS_BASE_WALK_DEPTH;
use super::ts_field_declaration::ts_field_declaration;
use super::ts_field_read::TsFieldRead;
use super::ts_named_class::ts_named_class;
use crate::name_match::method_call::declared_supertypes;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;

/// `field`'s declaration on `cls`, `depth` classes up from the calling class, with the class it is written in (fork
/// `tsFieldThroughBases`, `name-matcher.ts:30892-30909`): `cls`'s own (`ts_field_declaration`, an `Unhandled` read
/// included, which ends the walk there); else None at `TS_BASE_WALK_DEPTH`; else the first found up each class `cls`'s
/// head extends (`declared_supertypes`), each the class `cls`'s file names by it (`ts_named_class`), a class not
/// found or `cls` itself skipped.
pub(super) fn ts_field_through_bases(
    cls: &Node,
    field: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
    depth: usize,
) -> Option<(TsFieldRead, Node)> {
    if let Some(read) = ts_field_declaration(cls, field, ctx) {
        return Some((read, cls.clone()));
    }
    if depth >= TS_BASE_WALK_DEPTH {
        return None;
    }
    declared_supertypes(cls, ctx).iter().find_map(|name| {
        let base = ts_named_class(name, cls, r, ctx, imports).filter(|base| base.id != cls.id)?;
        ts_field_through_bases(&base, field, r, ctx, imports, depth + 1)
    })
}

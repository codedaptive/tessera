//! `rust_binding_type`: annotations, initializers and pattern fields all retain lexical type identity.

use super::{rust_iterated_element, rust_site_type, rust_tuple_field, rust_value_type};
use crate::rust::scopes::RustBinding;
use crate::rust::scopes::RustBindingKind;
use crate::rust::scopes::RustScopes;
use crate::rust::types::RustWrittenType;
use crate::rust::RustCx;
use ::resolve_base::types::UnresolvedRef;

pub(crate) fn rust_binding_type(
    b: &RustBinding,
    scopes: &RustScopes,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Option<RustWrittenType> {
    if let Some(text) = &b.ty {
        return Some(RustWrittenType {
            text: text.clone(),
            file: r.file_path.clone(),
            at: b.at,
            ..Default::default()
        });
    }
    if b.kind == RustBindingKind::For {
        let element = rust_iterated_element(b.scrutinee.as_deref()?, b.at, scopes, r, cx, depth)?;
        return match &b.site {
            Some(site) if site.path.is_empty() => rust_tuple_field(&element, site.index?),
            Some(_) => None,
            None => Some(element),
        };
    }
    if let Some(init) = &b.init {
        return rust_value_type(init, b.at, scopes, r, cx, depth);
    }
    rust_site_type(
        b.site.as_ref()?,
        b.scrutinee.as_deref(),
        b.at,
        scopes,
        r,
        cx,
        depth,
    )
}

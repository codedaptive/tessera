//! `rust_site_type`: a bound pattern name has its variant or struct field's declared type.

use super::{rust_declared_fields, rust_tuple_field, rust_value_type};
use crate::rust::modules::rust_node_offset;
use crate::rust::scope::rust_scopes_of;
use crate::rust::scopes::split_rust_top_level;
use crate::rust::scopes::RustPatternSite;
use crate::rust::scopes::RustScopes;
use crate::rust::types::rust_path_head;
use crate::rust::types::rust_type_lookup;
use crate::rust::types::RustWrittenType;
use crate::rust::RustCx;
use ::resolve_base::types::UnresolvedRef;
use ::shared::NodeKind;

pub(crate) fn rust_site_type(
    site: &RustPatternSite,
    scrutinee: Option<&str>,
    at: usize,
    scopes: &RustScopes,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Option<RustWrittenType> {
    if site.path.is_empty() {
        return rust_tuple_field(
            &rust_value_type(scrutinee?, at, scopes, r, cx, depth + 1)?,
            site.index?,
        );
    }
    let path: Vec<String> = site.path.split("::").map(String::from).collect();
    let last = path.last()?;
    if path.len() == 1 && matches!(last.as_str(), "Some" | "Ok" | "Err") {
        if site.index != Some(0) {
            return None;
        }
        let value = rust_value_type(scrutinee?, at, scopes, r, cx, depth + 1)?;
        let (_, name, args) = rust_path_head(
            value
                .text
                .trim_start_matches('&')
                .trim_start()
                .trim_start_matches("mut "),
        )?;
        let parts = split_rust_top_level(&args, b',');
        let index = match (last.as_str(), name.as_str()) {
            ("Some", "Option") | ("Ok", "Result") => 0,
            ("Err", "Result") => 1,
            _ => return None,
        };
        return Some(RustWrittenType {
            text: parts.get(index)?.to_string(),
            ..value
        });
    }
    let (owner, decl) = pattern_declaration(&path, at, r, cx)?;
    let fields = rust_declared_fields(&decl, cx)?;
    let text = if let Some(index) = site.index {
        fields.tuple.get(index)?
    } else {
        fields.named.get(site.field.as_ref()?)?
    };
    let own_scopes = rust_scopes_of(&decl.file_path, cx)?;
    Some(RustWrittenType {
        text: text.clone(),
        file: decl.file_path.clone(),
        at: rust_node_offset(&decl, &own_scopes.line_starts, cx),
        self_ty: Some(owner.name.clone()),
        generics: Some(rust_declared_fields(&owner, cx)?.generics),
        ..Default::default()
    })
}

fn pattern_declaration(
    path: &[String],
    at: usize,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<(::shared::Node, ::shared::Node)> {
    let last = path.last()?;
    let types = if path.len() > 1 {
        rust_type_lookup(
            &path[path.len() - 2],
            &path[..path.len() - 2],
            &r.file_path,
            at,
            r,
            cx,
        )
        .0
    } else {
        rust_type_lookup(last, &[], &r.file_path, at, r, cx).0
    };
    if types.len() != 1 {
        return None;
    }
    let owner = &types[0];
    if path.len() == 1 {
        return Some((owner.clone(), owner.clone()));
    }
    if owner.kind != NodeKind::Enum {
        return None;
    }
    let decl = cx
        .ctx
        .get_nodes_in_file(&owner.file_path)
        .into_iter()
        .find(|n| {
            n.kind == NodeKind::EnumMember
                && n.qualified_name == format!("{}::{last}", owner.qualified_name)
        })?;
    Some((owner.clone(), decl))
}

//! `match_rust_self_field_call`: self's field is typed from its struct, never a method-name guess.

use crate::rust::calls::rust_typed_method_call;
use crate::rust::modules::rust_ref_offset;
use crate::rust::scope::rust_scopes_of;
use crate::rust::types::rust_captures;
use crate::rust::types::rust_read_type;
use crate::rust::values::rust_field_value;
use crate::rust::RustCx;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;

pub(crate) fn match_rust_self_field_call(
    field: &str,
    method: &str,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<ResolvedRef> {
    if rust_captures(r"^(?:[A-Za-z_]\w*|\d+)$", field).is_none() {
        return None;
    }
    let scopes = rust_scopes_of(&r.file_path, cx)?;
    let written = rust_field_value("self", field, rust_ref_offset(r, cx), &scopes, r, cx, 0)?;
    rust_typed_method_call(&rust_read_type(&written, r, cx), method, r, cx, 0).flatten()
}

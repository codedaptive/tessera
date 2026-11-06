//! `match_rust_typed_receiver_call`: binding scope decides both successful and authoritative absent targets.

use crate::resolve::rust::{
    calls::rust_typed_method_call,
    modules::rust_ref_offset,
    scope::rust_scopes_of,
    scopes::rust_binding_at,
    types::{rust_read_type, RustCallResult},
    values::rust_binding_type,
    RustCx,
};
use crate::resolve::types::UnresolvedRef;

pub(crate) fn match_rust_typed_receiver_call(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    cx: RustCx,
) -> RustCallResult {
    let Some(scopes) = rust_scopes_of(&r.file_path, cx) else {
        return RustCallResult::NotApplicable;
    };
    let Some((b, ambiguous)) = rust_binding_at(&scopes, receiver, rust_ref_offset(r, cx)) else {
        return RustCallResult::NotApplicable;
    };
    let unread = RustCallResult::Unread(scopes.line_starts.partition_point(|s| *s <= b.at));
    if ambiguous {
        return unread;
    }
    let Some(written) = rust_binding_type(b, &scopes, r, cx, 0) else {
        return unread;
    };
    match rust_typed_method_call(&rust_read_type(&written, r, cx), method, r, cx, 0) {
        Some(result) => RustCallResult::Answer(result),
        None => unread,
    }
}

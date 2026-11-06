//! `match_rust_written_receiver_call`: bare and normalized chain calls are typed from their written receiver.

use super::rust_receiver_text;
use crate::resolve::rust::{
    calls::{rust_derived_trait_method, rust_methods_named, rust_typed_method_call},
    modules::rust_ref_offset,
    scope::rust_scopes_of,
    types::{
        rust_read_type, rust_std_methods, rust_type_lookup, RustCallResult, RustTypeKind,
        RustTypeRead,
    },
    values::rust_value_type,
    RustCx,
};
use crate::resolve::types::UnresolvedRef;

/// The typed lookup's answer for the receiver's written type; when it names no method, the derive fallback, which the
/// fork tries on a written receiver only (26743–26745). An unread lookup leaves the call to the other strategies.
pub(crate) fn match_rust_written_receiver_call(r: &UnresolvedRef, cx: RustCx) -> RustCallResult {
    let Some(scopes) = rust_scopes_of(&r.file_path, cx) else {
        return RustCallResult::NotApplicable;
    };
    let Some(receiver) = rust_receiver_text(r, cx) else {
        return RustCallResult::NotApplicable;
    };
    let Some(written) = rust_value_type(&receiver, rust_ref_offset(r, cx), &scopes, r, cx, 0)
    else {
        return RustCallResult::NotApplicable;
    };
    let read = rust_read_type(&written, r, cx);
    if undeclared_without_method(&read, r, cx) {
        return RustCallResult::NotApplicable;
    }
    match rust_typed_method_call(&read, &r.reference_name, r, cx, 0) {
        Some(None) => {
            RustCallResult::Answer(rust_derived_trait_method(&read, &r.reference_name, r, cx))
        }
        Some(result) => RustCallResult::Answer(result),
        None => RustCallResult::NotApplicable,
    }
}

/// A named type no declaration the index holds names, which neither a std wrapper around it nor any project method of
/// that name answers: the name strategies decide.
fn undeclared_without_method(read: &RustTypeRead, r: &UnresolvedRef, cx: RustCx) -> bool {
    let RustTypeKind::Named { name, path, .. } = &read.kind else {
        return false;
    };
    !read
        .wrappers
        .iter()
        .any(|w| rust_std_methods(w, &r.reference_name, true))
        && rust_type_lookup(name, path, &read.written.file, read.written.at, r, cx).2
        && rust_methods_named(name, &r.reference_name, cx).is_empty()
}

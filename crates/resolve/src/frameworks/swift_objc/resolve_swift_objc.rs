//! Route bridge references by their source language, leaving other languages to ordinary resolution.

use super::{
    resolve_objc_call_to_swift::resolve_objc_call_to_swift,
    resolve_swift_call_to_objc::resolve_swift_call_to_objc, SwiftObjcFramework,
};
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;

pub(super) fn resolve_swift_objc(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    framework: &SwiftObjcFramework,
) -> Option<ResolvedRef> {
    match r.language {
        Language::Swift => resolve_swift_call_to_objc(r, ctx, framework),
        Language::Objc => resolve_objc_call_to_swift(r, ctx),
        _ => None,
    }
}

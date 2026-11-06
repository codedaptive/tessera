//! SwiftUI conventions; the kernel's view/app struct is already the only node needed.

use super::{detect_swiftui::detect_swiftui, resolve_swiftui::resolve_swiftui};
use ::resolve_base::context::ResolutionContext;
use crate::frameworks::FrameworkResolver;
use crate::rust::RustMemo;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;

pub(crate) struct SwiftuiFramework;

impl FrameworkResolver for SwiftuiFramework {
    fn name(&self) -> &str {
        "swiftui"
    }
    fn languages(&self) -> Option<&[Language]> {
        Some(&[Language::Swift])
    }
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(detect_swiftui(ctx))
    }
    fn resolve(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        _rust: &RustMemo,
    ) -> Option<ResolvedRef> {
        resolve_swiftui(r, ctx)
    }
}

//! SwiftUI conventions; the kernel's view/app struct is already the only node needed.

use super::{detect_swiftui::detect_swiftui, resolve_swiftui::resolve_swiftui};
use crate::resolve::{
    context::ResolutionContext,
    frameworks::FrameworkResolver,
    rust::RustMemo,
    types::{ResolvedRef, UnresolvedRef},
};
use crate::shared::Language;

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

//! UIKit conventions; controllers and views keep their kernel class nodes without duplicates.

use super::{detect_uikit::detect_uikit, resolve_uikit::resolve_uikit};
use crate::resolve::{
    context::ResolutionContext,
    frameworks::FrameworkResolver,
    rust::RustMemo,
    types::{ResolvedRef, UnresolvedRef},
};
use crate::shared::Language;

pub(crate) struct UikitFramework;

impl FrameworkResolver for UikitFramework {
    fn name(&self) -> &str {
        "uikit"
    }
    fn languages(&self) -> Option<&[Language]> {
        Some(&[Language::Swift])
    }
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(detect_uikit(ctx))
    }
    fn resolve(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        _rust: &RustMemo,
    ) -> Option<ResolvedRef> {
        resolve_uikit(r, ctx)
    }
}

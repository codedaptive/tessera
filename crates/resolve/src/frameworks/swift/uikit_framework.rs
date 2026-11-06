//! UIKit conventions; controllers and views keep their kernel class nodes without duplicates.

use super::{detect_uikit::detect_uikit, resolve_uikit::resolve_uikit};
use ::resolve_base::context::ResolutionContext;
use crate::frameworks::FrameworkResolver;
use crate::rust::RustMemo;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;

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

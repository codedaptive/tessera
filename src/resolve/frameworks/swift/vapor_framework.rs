//! Vapor route extraction and Swift handler/model conventions.

use super::{
    detect_vapor::detect_vapor, extract_vapor::extract_vapor, resolve_vapor::resolve_vapor,
};
use crate::resolve::{
    context::ResolutionContext,
    frameworks::{FrameworkExtractionResult, FrameworkResolver},
    rust::RustMemo,
    types::{ResolvedRef, UnresolvedRef},
};
use crate::shared::Language;

pub(crate) struct VaporFramework;

impl FrameworkResolver for VaporFramework {
    fn name(&self) -> &str {
        "vapor"
    }
    fn languages(&self) -> Option<&[Language]> {
        Some(&[Language::Swift])
    }
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(detect_vapor(ctx))
    }
    fn claims_reference(&self, name: &str) -> bool {
        regex::Regex::new(
            r"^((?:[A-Za-z_][A-Za-z0-9_]*\.)*[A-Za-z_][A-Za-z0-9_]*)?@([A-Za-z_][A-Za-z0-9_]*)$",
        )
        .is_ok_and(|pattern| pattern.is_match(name))
    }
    fn resolve(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        _rust: &RustMemo,
    ) -> Option<ResolvedRef> {
        resolve_vapor(r, ctx)
    }
    fn extract(&self, file: &str, content: &str) -> FrameworkExtractionResult {
        extract_vapor(file, content)
    }
}

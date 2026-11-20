//! Vapor route extraction and Swift handler/model conventions.

use super::{
    detect_vapor::detect_vapor, extract_vapor::extract_vapor, resolve_vapor::resolve_vapor,
};
use ::resolve_base::context::ResolutionContext;
use crate::frameworks::now_millis::now_millis;
use crate::frameworks::FrameworkExtractionResult;
use crate::frameworks::FrameworkResolver;
use crate::rust::RustMemo;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use regex::Regex;
use std::sync::LazyLock;

/// A Vapor handler reference: an optional dotted type path, `@`, then the method name.
static HANDLER_REFERENCE: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(
        r"^((?:[A-Za-z_][A-Za-z0-9_]*\.)*[A-Za-z_][A-Za-z0-9_]*)?@([A-Za-z_][A-Za-z0-9_]*)$",
    )
});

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
        HANDLER_REFERENCE
            .as_ref()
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
        extract_vapor(file, content, now_millis())
    }
}

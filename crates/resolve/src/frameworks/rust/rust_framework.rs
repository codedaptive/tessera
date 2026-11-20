//! Cargo detection and the Rust framework's naming and route extension points.

use super::extract_rust::extract_rust;
use super::resolve_rust::resolve_rust;
use crate::frameworks::now_millis::now_millis;
use ::resolve_base::context::ResolutionContext;
use crate::frameworks::FrameworkExtractionResult;
use crate::frameworks::FrameworkResolver;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;

pub(crate) struct RustFramework;

impl FrameworkResolver for RustFramework {
    fn name(&self) -> &str {
        "rust"
    }
    fn languages(&self) -> Option<&[Language]> {
        Some(&[Language::Rust])
    }
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(ctx.file_exists("Cargo.toml"))
    }
    fn resolve(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        rust: &RustMemo,
    ) -> Option<ResolvedRef> {
        resolve_rust(r, RustCx { ctx, memo: rust })
    }
    fn extract(&self, file: &str, content: &str) -> FrameworkExtractionResult {
        extract_rust(file, content, now_millis())
    }
}

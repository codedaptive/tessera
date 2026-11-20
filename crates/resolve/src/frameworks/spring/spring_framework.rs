//! The Spring framework resolver (fork 4fdda779 src/resolution/frameworks/java.ts:12-331).

use super::detect_spring::detect_spring;
use super::extract_spring::extract_spring;
use super::resolve_spring::resolve_spring;
use crate::frameworks::now_millis::now_millis;
use crate::frameworks::{FrameworkExtractionResult, FrameworkResolver};
use crate::rust::RustMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::{ResolvedRef, UnresolvedRef};
use ::shared::Language;

pub(crate) struct SpringFramework;

impl FrameworkResolver for SpringFramework {
    fn name(&self) -> &str {
        "spring"
    }
    fn languages(&self) -> Option<&[Language]> {
        Some(&[Language::Java, Language::Kotlin, Language::Yaml, Language::Properties])
    }
    // java.ts:16-22: a `@ConfigurationProperties` reference is `{prefix}:prefix`, a spelling no declaration carries,
    // so the resolver's name-existence filter would drop it.
    fn claims_reference(&self, name: &str) -> bool {
        name.ends_with(":prefix")
    }
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(detect_spring(ctx))
    }
    fn resolve(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext, _rust: &RustMemo) -> Option<ResolvedRef> {
        resolve_spring(r, ctx)
    }
    fn extract(&self, file: &str, content: &str) -> FrameworkExtractionResult {
        extract_spring(file, content, now_millis())
    }
}

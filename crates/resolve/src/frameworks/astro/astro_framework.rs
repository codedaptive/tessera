//! The Astro framework resolver (fork 4fdda779 src/resolution/frameworks/astro.ts:28-160): applies to every language
//! (the fork lists none), detects Astro from `package.json` or `.astro` files (:31-49), resolves page components, the
//! `Astro` global, `astro:*` virtual modules and PascalCase components (:51-102), and extracts `src/pages/` routes
//! (:104-159).

use super::{
    detect_astro::detect_astro, extract_astro_routes::extract_astro_routes, resolve_astro::resolve_astro,
};
use crate::frameworks::now_millis::now_millis;
use crate::frameworks::{FrameworkExtractionResult, FrameworkResolver};
use crate::rust::RustMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;

pub(crate) struct AstroFramework;

impl FrameworkResolver for AstroFramework {
    fn name(&self) -> &str {
        "astro"
    }
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(detect_astro(ctx))
    }
    fn resolve(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        _rust: &RustMemo,
    ) -> Option<ResolvedRef> {
        resolve_astro(r, ctx)
    }
    fn extract(&self, file: &str, content: &str) -> FrameworkExtractionResult {
        extract_astro_routes(file, content, now_millis())
    }
}

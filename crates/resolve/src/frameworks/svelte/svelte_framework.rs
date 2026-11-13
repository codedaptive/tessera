//! The Svelte framework resolver (fork 4fdda779 src/resolution/frameworks/svelte.ts:46-51): extracts nothing, applies
//! to Svelte, TypeScript and JavaScript references, and resolves only the `$lib/` alias.

use super::{detect_svelte::detect_svelte, resolve_svelte_lib_alias::resolve_svelte_lib_alias};
use crate::frameworks::FrameworkResolver;
use crate::rust::RustMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;

pub(crate) struct SvelteFramework;

impl FrameworkResolver for SvelteFramework {
    fn name(&self) -> &str {
        "svelte"
    }
    fn languages(&self) -> Option<&[Language]> {
        Some(&[Language::Svelte])
    }
    // svelte.ts:48-50: a SvelteKit `+page.ts` or `hooks.server.ts` imports `$lib/` (and `.svelte.ts` modules carry runes).
    fn resolve_languages(&self) -> Option<&[Language]> {
        Some(&[Language::Svelte, Language::Typescript, Language::Javascript])
    }
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(detect_svelte(ctx))
    }
    fn resolve(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        _rust: &RustMemo,
    ) -> Option<ResolvedRef> {
        resolve_svelte_lib_alias(r, ctx)
    }
}

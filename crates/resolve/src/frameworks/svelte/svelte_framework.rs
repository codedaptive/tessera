//! The Svelte framework resolver (fork 4fdda779 src/resolution/frameworks/svelte.ts:46-190): applies to Svelte,
//! TypeScript and JavaScript references, resolves the `$lib/` alias (:108-125) and the `$app/` and `$env/` modules
//! (:127-135), and extracts a route node for each `+page.svelte` (:154-190). Runes, stores and PascalCase components
//! (:74-149) are not ported.

use super::{
    detect_svelte::detect_svelte, resolve_svelte_lib_alias::resolve_svelte_lib_alias,
    resolve_sveltekit_module::resolve_sveltekit_module, svelte_route_node::svelte_route_node,
};
use crate::frameworks::now_millis::now_millis;
use crate::frameworks::{FrameworkExtractionResult, FrameworkResolver};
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
    // svelte.ts:49-51: a SvelteKit `+page.ts` or `hooks.server.ts` imports `$lib/` and `$app/` (and `.svelte.ts`
    // modules carry runes).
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
        resolve_svelte_lib_alias(r, ctx).or_else(|| resolve_sveltekit_module(r))
    }
    fn extract(&self, file: &str, _content: &str) -> FrameworkExtractionResult {
        FrameworkExtractionResult {
            nodes: svelte_route_node(file, now_millis()).into_iter().collect(),
            ..FrameworkExtractionResult::default()
        }
    }
}

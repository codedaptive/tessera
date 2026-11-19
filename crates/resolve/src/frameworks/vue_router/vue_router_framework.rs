//! The Vue Router resolver (fork frameworks/vue-router.ts:405-556): routes declared in a `createRouter({ routes })`
//! table become route nodes bound to their components, and `router.push({ name })`, `router.push('/x')` and
//! `navigateTo('/x')` become `navigates` edges. The fork's `navigation` (:418-422) and `appDependencies` (:408)
//! fields feed paths this port does not have, and are not ported.

use super::{
    extract_vue_routes::extract_vue_routes, resolve_vue_router::resolve_vue_router, route_languages::ROUTE_LANGUAGES,
    vue_nav_verb::vue_nav_verb, vue_route_table::VueRouteTable,
};
use crate::frameworks::package_deps::depends_on;
use crate::frameworks::{FrameworkExtractionResult, FrameworkResolver};
use crate::rust::RustMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::{ResolvedRef, UnresolvedRef};
use ::shared::{Language, Node};
use std::sync::Mutex;

#[derive(Default)]
pub(crate) struct VueRouterFramework {
    // The route nodes last read and the table built from them, rebuilt when the nodes differ and emptied by
    // clear_caches; the fork caches per context in a WeakMap keyed on the node array's identity (:251-256).
    pub(super) table_cache: Mutex<(Vec<Node>, VueRouteTable)>,
}

impl FrameworkResolver for VueRouterFramework {
    fn name(&self) -> &str {
        "vue-router"
    }
    fn languages(&self) -> Option<&[Language]> {
        Some(&ROUTE_LANGUAGES)
    }
    // :410-412: a Vue Router or Nuxt app declares one of them in a manifest.
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(depends_on(ctx, &["vue-router", "nuxt", "nuxt3"]))
    }
    fn resolve(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext, _rust: &RustMemo) -> Option<ResolvedRef> {
        resolve_vue_router(r, ctx, self)
    }
    // :414-416: navigation calls, and the route references `extract` names.
    fn claims_reference(&self, name: &str) -> bool {
        vue_nav_verb(name).is_some() || name.starts_with("import:") || name.starts_with("layout:")
    }
    fn extract(&self, file: &str, content: &str) -> FrameworkExtractionResult {
        extract_vue_routes(file, content)
    }
    fn clear_caches(&self) {
        *self.table_cache.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Default::default();
    }
}

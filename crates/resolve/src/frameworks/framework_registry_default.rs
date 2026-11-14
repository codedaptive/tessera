//! Seven framework resolvers in fork discovery order (fork frameworks/index.ts:59-61,82,86-90).

use super::rust::RustFramework;
use super::svelte::SvelteFramework;
use super::sveltekit_router::SveltekitRouterFramework;
use super::swift::SwiftuiFramework;
use super::swift::UikitFramework;
use super::swift::VaporFramework;
use super::swift_objc::SwiftObjcFramework;
use super::FrameworkRegistry;
use std::sync::Arc;

impl Default for FrameworkRegistry {
    fn default() -> Self {
        Self {
            resolvers: vec![
                Arc::new(SvelteFramework),
                Arc::new(SveltekitRouterFramework::default()),
                Arc::new(RustFramework),
                Arc::new(SwiftuiFramework),
                Arc::new(UikitFramework),
                Arc::new(VaporFramework),
                Arc::new(SwiftObjcFramework::default()),
            ],
        }
    }
}

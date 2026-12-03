//! Fifteen framework resolvers in fork discovery order (fork frameworks/index.ts:50,59,61,66,68,76,79,82,84,86-90,102,104).

use super::aspnet::AspnetFramework;
use super::astro::AstroFramework;
use super::cics::CicsFramework;
use super::express::ExpressFramework;
use super::go::GoFramework;
use super::rust::RustFramework;
use super::spring::SpringFramework;
use super::svelte::SvelteFramework;
use super::sveltekit_router::SveltekitRouterFramework;
use super::swift::SwiftuiFramework;
use super::swift::UikitFramework;
use super::swift::VaporFramework;
use super::swift_objc::SwiftObjcFramework;
use super::terraform::TerraformFramework;
use super::vue_router::VueRouterFramework;
use super::FrameworkRegistry;
use std::sync::Arc;

impl Default for FrameworkRegistry {
    fn default() -> Self {
        Self {
            resolvers: vec![
                Arc::new(ExpressFramework),
                Arc::new(SvelteFramework),
                Arc::new(SveltekitRouterFramework::default()),
                Arc::new(VueRouterFramework::default()),
                Arc::new(AstroFramework),
                Arc::new(SpringFramework),
                Arc::new(GoFramework),
                Arc::new(RustFramework),
                Arc::new(AspnetFramework),
                Arc::new(SwiftuiFramework),
                Arc::new(UikitFramework),
                Arc::new(VaporFramework),
                Arc::new(SwiftObjcFramework::default()),
                Arc::new(CicsFramework::default()),
                Arc::new(TerraformFramework),
            ],
        }
    }
}

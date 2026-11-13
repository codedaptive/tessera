//! Six framework resolvers in fork discovery order.

use super::rust::RustFramework;
use super::svelte::SvelteFramework;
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
                Arc::new(RustFramework),
                Arc::new(SwiftuiFramework),
                Arc::new(UikitFramework),
                Arc::new(VaporFramework),
                Arc::new(SwiftObjcFramework::default()),
            ],
        }
    }
}

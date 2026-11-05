//! Five framework resolvers in fork discovery order.

use super::{
    rust::RustFramework,
    swift::{SwiftuiFramework, UikitFramework, VaporFramework},
    swift_objc::SwiftObjcFramework,
    FrameworkRegistry,
};
use std::sync::Arc;

impl Default for FrameworkRegistry {
    fn default() -> Self {
        Self {
            resolvers: vec![
                Arc::new(RustFramework),
                Arc::new(SwiftuiFramework),
                Arc::new(UikitFramework),
                Arc::new(VaporFramework),
                Arc::new(SwiftObjcFramework::default()),
            ],
        }
    }
}

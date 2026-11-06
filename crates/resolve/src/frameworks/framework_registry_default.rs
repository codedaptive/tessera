//! Four framework resolvers, including the Swift–Objective-C bridge, in fork discovery order.

use super::{
    swift::{SwiftuiFramework, UikitFramework, VaporFramework},
    swift_objc::SwiftObjcFramework,
    FrameworkRegistry,
};
use std::sync::Arc;

impl Default for FrameworkRegistry {
    fn default() -> Self {
        Self {
            resolvers: vec![
                Arc::new(SwiftuiFramework),
                Arc::new(UikitFramework),
                Arc::new(VaporFramework),
                Arc::new(SwiftObjcFramework::default()),
            ],
        }
    }
}

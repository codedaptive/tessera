//! The implemented Swift frameworks in fork discovery order.

use super::{
    swift::{SwiftuiFramework, UikitFramework, VaporFramework},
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
            ],
        }
    }
}

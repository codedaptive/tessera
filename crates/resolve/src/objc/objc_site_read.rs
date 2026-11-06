//! `ObjcSite::read`.

use super::objc_call_shape::objc_call_shape;
use super::objc_hierarchy_at::objc_hierarchy_at;
use super::objc_shape::ObjcShape;
use super::objc_site::ObjcSite;
use crate::resolve::context::ResolutionContext;
use crate::resolve::types::UnresolvedRef;

impl<'r> ObjcSite<'r> {
    /// Reads the reference's call shape (`objc_call_shape`) and, for a message to `self` or `super`, the sender's
    /// class hierarchy (`objc_hierarchy_at`).
    pub fn read(r: &'r UnresolvedRef, ctx: &dyn ResolutionContext) -> Self {
        let shape = objc_call_shape(r, ctx);
        let sends = matches!(shape, Some(ObjcShape::SelfSend | ObjcShape::SuperSend));
        let hierarchy = if sends {
            objc_hierarchy_at(r, ctx)
        } else {
            None
        };
        ObjcSite {
            r,
            shape,
            hierarchy,
        }
    }
}

//! `SwiftCallSite::admits`.

use super::is_swift_call_target::is_swift_call_target;
use super::swift_call_site::SwiftCallSite;
use crate::resolve::context::ResolutionContext;
use crate::shared::Node;

impl SwiftCallSite<'_> {
    /// Whether the call as written can mean `n` (`is_swift_call_target`); no site admits everything.
    pub fn admits(&self, n: &Node, ctx: &dyn ResolutionContext) -> bool {
        self.call
            .as_ref()
            .is_none_or(|call| is_swift_call_target(n, call, &self.hierarchy, self.r, ctx))
    }
}

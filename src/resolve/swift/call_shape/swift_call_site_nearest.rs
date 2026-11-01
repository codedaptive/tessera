//! `SwiftCallSite::nearest`.

use super::nearest_swift_members::nearest_swift_members;
use super::swift_call_kind::SwiftCallKind;
use super::swift_call_site::SwiftCallSite;
use crate::shared::Node;

impl SwiftCallSite<'_> {
    /// The candidates left to rank: for a call with no receiver or through `self.` / `super.`, the nearest members
    /// (`nearest_swift_members`); otherwise all of them.
    pub fn nearest(&self, candidates: Vec<Node>) -> Vec<Node> {
        match &self.call {
            Some(call) if call.kind != SwiftCallKind::Chained => {
                nearest_swift_members(candidates, &self.hierarchy)
            }
            _ => candidates,
        }
    }
}

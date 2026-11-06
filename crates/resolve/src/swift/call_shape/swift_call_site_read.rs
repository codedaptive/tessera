//! `SwiftCallSite::read`.

use std::sync::OnceLock;

use regex::Regex;

use super::read_swift_call::read_swift_call;
use super::swift_call_site::SwiftCallSite;
use super::swift_hierarchy_at::swift_hierarchy_at;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

impl<'r> SwiftCallSite<'r> {
    /// Reads a Swift `calls` reference to a plain identifier: how it is written (`read_swift_call`) and the types around
    /// it (`swift_hierarchy_at`). Any other reference reads as no site, which admits everything.
    pub fn read(r: &'r UnresolvedRef, ctx: &dyn ResolutionContext) -> Self {
        static IDENT: OnceLock<Regex> = OnceLock::new();
        let ident = IDENT.get_or_init(|| {
            Regex::new(r"^[A-Za-z_]\w*$").expect("the identifier pattern is a valid regex")
        });
        let applies = r.language == Language::Swift
            && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
            && ident.is_match(&r.reference_name);
        let call = if applies {
            read_swift_call(r, ctx)
        } else {
            None
        };
        let hierarchy = if call.is_some() {
            swift_hierarchy_at(r, ctx)
        } else {
            Vec::new()
        };
        SwiftCallSite { r, call, hierarchy }
    }
}

//! `SwiftTypes::member_type_path`: the path of the type a member is declared on, past misnesting methods.

use super::swift_types::SwiftTypes;
use ::shared::Node;
use ::shared::NodeKind;

impl SwiftTypes<'_> {
    /// The path of the type a member is declared on (fork `memberTypePath`): its owner path less the methods the grammar
    /// can nest it under. An `if try await f(a,⏎ b) {` ends a method late, so a member declared after it is indexed as
    /// `Receiver::restore::receivedFacts`. A segment is dropped only where the member's own file indexes a method or
    /// function of exactly that qualified name around it. `None` when no type encloses it (a top-level function). A
    /// method's real local function is read the same way: the index does not tell the two apart, so
    /// `resolve_swift_type_call` declines both.
    pub(super) fn member_type_path(&self, member: &Node) -> Option<String> {
        if let Some(hit) = self.memo.type_owners.get(&member.id) {
            return hit;
        }
        let path = member.qualified_name.rfind("::").and_then(|cut| {
            let in_file = self.ctx.shared_nodes_in_file(&member.file_path);
            let encloses = |qualified: &str| {
                in_file.iter().any(|n| {
                    matches!(n.kind, NodeKind::Method | NodeKind::Function)
                        && n.qualified_name == qualified
                        && n.start_line <= member.start_line
                        && n.end_line >= member.end_line
                })
            };
            let mut prefix = Some(&member.qualified_name[..cut]);
            while let Some(p) = prefix.filter(|p| encloses(p)) {
                prefix = p.rfind("::").map(|up| &p[..up]);
            }
            prefix.map(|p| self.written_owner_path(p, member))
        });
        self.memo.type_owners.put(member.id.clone(), path)
    }
}

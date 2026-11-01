//! `SwiftTypes::owner_path`: the full path of the type a member is declared on.

use super::swift_types::SwiftTypes;
use crate::shared::Node;

impl SwiftTypes<'_> {
    /// The full path of the type a member is declared on (fork `ownerPath`): its qualified name less the member, with
    /// the outermost extension's written path read back (`written_owner_path`), since a qualified name starts at the
    /// outermost declaration in its file and an extension is named by its last segment. `None` for a top-level node.
    pub(super) fn owner_path(&self, member: &Node) -> Option<String> {
        if let Some(hit) = self.memo.owners.get(&member.id) {
            return hit;
        }
        let path = member
            .qualified_name
            .rfind("::")
            .map(|cut| self.written_owner_path(&member.qualified_name[..cut], member));
        self.memo.owners.put(member.id.clone(), path)
    }
}

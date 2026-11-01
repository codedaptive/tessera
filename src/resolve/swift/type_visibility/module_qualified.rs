//! `SwiftTypes::module_qualified`: is a path the owner behind a module qualifier?

use super::is_type_kind::is_type_kind;
use super::swift_types::SwiftTypes;
use crate::shared::Language;

impl SwiftTypes<'_> {
    /// Whether `path` is `owner` behind one module qualifier (fork `moduleQualified`): `Vapor::HTTPStatus` for
    /// `HTTPStatus`, where `Vapor` names no project Swift type.
    pub(super) fn module_qualified(&self, owner: &str, path: &str) -> bool {
        let Some(head) = path.strip_suffix(owner).and_then(|h| h.strip_suffix("::")) else {
            return false;
        };
        !head.contains("::")
            && !self
                .ctx
                .get_nodes_by_name(head)
                .iter()
                .any(|n| n.language == Language::Swift && is_type_kind(n.kind))
    }
}

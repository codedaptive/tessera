//! `SwiftTypes::written_owner_path`: a member's owner path with its outermost extension read back as written.

use super::is_type_kind::is_type_kind;
use super::swift_types::SwiftTypes;
use crate::shared::Node;

impl SwiftTypes<'_> {
    /// `path`, a prefix of `member`'s qualified name, with its outermost segment read back as written when that segment
    /// is an `extension` of a nested type enclosing `member` (fork `writtenOwnerPath`): `PackageController::GetRoute`
    /// becomes `API::PackageController::GetRoute` inside `extension API.PackageController {`.
    pub(super) fn written_owner_path(&self, path: &str, member: &Node) -> String {
        let first = path.split("::").next().unwrap_or(path);
        let outer = self
            .ctx
            .get_nodes_in_file(&member.file_path)
            .into_iter()
            .filter(|t| {
                t.name == first
                    && is_type_kind(t.kind)
                    && t.start_line <= member.start_line
                    && t.end_line >= member.end_line
            })
            .reduce(|out, t| {
                if t.start_line < out.start_line {
                    t
                } else {
                    out
                }
            });
        match outer.and_then(|o| self.extended_path(&o)) {
            Some(extended) => format!("{extended}{}", &path[first.len()..]),
            None => path.to_string(),
        }
    }
}

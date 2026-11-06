//! `SwiftTypes::type_path`: a type's path as `owner_path` writes a member's owner.

use super::swift_types::SwiftTypes;
use crate::shared::Node;

impl SwiftTypes<'_> {
    /// A type's path as `owner_path` writes a member's owner (fork `typePath`): `API::PackageController::GetRoute`.
    pub(super) fn type_path(&self, ty: &Node) -> String {
        match self.owner_path(ty) {
            Some(owner) => format!("{owner}::{}", ty.name),
            None => ty.name.clone(),
        }
    }
}

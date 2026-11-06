//! `SwiftTypes::names_a_type`: does the project declare a Swift type of this name?

use super::is_type_kind::is_type_kind;
use super::swift_types::SwiftTypes;
use crate::shared::Language;

impl SwiftTypes<'_> {
    /// Whether any Swift type node (an extension counts: it is indexed as a class) has this name.
    pub(super) fn names_a_type(&self, name: &str) -> bool {
        self.ctx
            .get_nodes_by_name(name)
            .iter()
            .any(|n| n.language == Language::Swift && is_type_kind(n.kind))
    }
}

//! Kinds the lexical text channel searches. An explicit empty list there means the broad fallback list from
//! context/index.ts, not every kind: unrestricted text search floods results with import and parameter nodes
//! whose names merely share the query's prefix. Exact, seed and graph expansion keep their own handling.

use super::FindRelevantContextOptions;
use crate::shared::NodeKind;

/// context/index.ts's text-search fallback, in its order: every kind but `parameter` and `import`.
const TEXT_FALLBACK_KINDS: [NodeKind; 21] = [
    NodeKind::File,
    NodeKind::Module,
    NodeKind::Class,
    NodeKind::Struct,
    NodeKind::Union,
    NodeKind::Interface,
    NodeKind::Trait,
    NodeKind::Protocol,
    NodeKind::Function,
    NodeKind::Method,
    NodeKind::Property,
    NodeKind::Field,
    NodeKind::Variable,
    NodeKind::Constant,
    NodeKind::Enum,
    NodeKind::EnumMember,
    NodeKind::TypeAlias,
    NodeKind::Namespace,
    NodeKind::Export,
    NodeKind::Route,
    NodeKind::Component,
];

impl FindRelevantContextOptions {
    /// Unset and nonempty lists match the ordinary channels; only an explicit empty list differs.
    pub(super) fn text_node_kinds(&self) -> &[NodeKind] {
        match self.node_kinds.as_deref() {
            Some([]) => &TEXT_FALLBACK_KINDS,
            _ => self.ordinary_node_kinds(),
        }
    }
}

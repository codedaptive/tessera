//! Shared helpers for Solidity extraction tests.
use ::shared::{EdgeKind, ExtractionResult, Language, Node, NodeKind, ReferenceKind};

pub const VAULT: &str = include_str!("fixtures/solidity/Vault.sol");
pub const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);
pub const EXTENDS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Extends);

pub fn extract_solidity(path: &str, source: &str) -> ExtractionResult {
    let result = ::extract::extract_markup_file(path, source, Language::Solidity);
    assert!(result.is_ok(), "{path}: Solidity is refused, not extracted: {result:?}");
    result.unwrap_or_default()
}

pub fn named<'a>(result: &'a ExtractionResult, kind: NodeKind, name: &str) -> &'a Node {
    result.nodes.iter().find(|n| n.kind == kind && n.name == name).unwrap_or_else(|| panic!("missing {kind:?} {name}"))
}

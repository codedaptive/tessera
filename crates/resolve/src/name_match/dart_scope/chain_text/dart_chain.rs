//! `DartChain`: a Dart chain as read back from one of its links.

use super::dart_chain_head::DartChainHead;
use super::dart_chain_link::DartChainLink;

/// A Dart chain (fork `DartChain`, `name-matcher.ts:5439`): its head, then its links in the order they are written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DartChain {
    pub(crate) head: DartChainHead,
    pub(crate) links: Vec<DartChainLink>,
}

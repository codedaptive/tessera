//! `SwiftTypes::extensions_only`: the project's extensions of a type it does not declare.

use super::chain::Chain;
use super::is_type_kind::is_type_kind;
use super::swift_types::SwiftTypes;
use crate::shared::Language;

impl SwiftTypes<'_> {
    /// The project's extensions of a type it does not declare, by the path each extends (fork `extensionsOnly`):
    /// `extension View2 {}` under `View2` when the index holds no declaration of `View2`. Empty when any project node of
    /// the name is a declaration: a conformance to it resolves to that declaration instead.
    pub(super) fn extensions_only(&self, name: &str) -> Chain {
        let mut by_path: Chain = Vec::new();
        let typed: Vec<_> = self
            .ctx
            .get_nodes_by_name(name)
            .into_iter()
            .filter(|n| n.language == Language::Swift && is_type_kind(n.kind))
            .collect();
        if typed.is_empty() || !typed.iter().all(|n| self.is_extension(n)) {
            return by_path;
        }
        for n in typed {
            let path = self
                .extended_path(&n)
                .unwrap_or_else(|| n.qualified_name.clone());
            match by_path.iter_mut().find(|(p, _)| *p == path) {
                Some((_, at)) => at.push(n),
                None => by_path.push((path, vec![n])),
            }
        }
        by_path
    }
}

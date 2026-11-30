//! `GoTypes::new`: read the Go types, their kinds and embeddings (fork 4fdda779, callback-synthesizer.ts:1137-1202).

use std::collections::HashMap;

use ::resolve_base::context::ResolutionContext;
use ::shared::{EdgeKind, Language, Node, NodeKind};

use super::go_types::GoTypes;
use super::is_go_embedding;
use crate::synthesis::SynthesisGraph;

impl<'a> GoTypes<'a> {
    /// The Go structs and type aliases interleaved, and the Go interfaces, each ordered by file path, start line and
    /// id as the fork's `iterateNodesByKindIn` (:1137-1151); the types each embeds, read off its declared `extends` and
    /// `implements` edges in `edges_out` order and kept when `is_go_embedding` says so with each type's kind, an
    /// interface's as `Interface` (:1153-1158, :1186-1201); and what each embeds from outside the index (`GoTypes::outside`).
    pub(super) fn new(graph: &'a dyn SynthesisGraph, ctx: &'a dyn ResolutionContext) -> GoTypes<'a> {
        let implementers = go_nodes(graph, &[NodeKind::Struct, NodeKind::TypeAlias]);
        let interfaces = go_nodes(graph, &[NodeKind::Interface]);
        let mut ids: Vec<&str> = Vec::new();
        let mut kinds = HashMap::new();
        for (id, kind) in implementers.iter().map(|n| (&n.id, n.kind)).chain(interfaces.iter().map(|i| (&i.id, NodeKind::Interface))) {
            if kinds.insert(id.clone(), kind).is_none() {
                ids.push(id);
            }
        }
        let kind_of = |id: &str| kinds.get(id).copied();
        let mut embeds: HashMap<String, Vec<String>> = HashMap::new();
        for id in &ids {
            for edge in graph.edges_out(id, &[EdgeKind::Extends, EdgeKind::Implements]) {
                if is_go_embedding(&edge, &kind_of) {
                    embeds.entry(edge.source).or_default().push(edge.target);
                }
            }
        }
        let outside = GoTypes::outside(graph, ctx, &ids);
        GoTypes {
            graph,
            ctx,
            implementers,
            interfaces,
            embeds,
            outside,
            own: Default::default(),
            arities: Default::default(),
            types: Default::default(),
            aliases: Default::default(),
            parameters: Default::default(),
        }
    }
}

/// The Go nodes of `kinds` in one list ordered by file path, start line and id.
fn go_nodes(graph: &dyn SynthesisGraph, kinds: &[NodeKind]) -> Vec<Node> {
    let mut nodes: Vec<Node> = kinds
        .iter()
        .flat_map(|kind| graph.nodes_of_kind(*kind))
        .filter(|n| n.language == Language::Go)
        .collect();
    nodes.sort_by(|a, b| (&a.file_path, a.start_line, &a.id).cmp(&(&b.file_path, b.start_line, &b.id)));
    nodes
}

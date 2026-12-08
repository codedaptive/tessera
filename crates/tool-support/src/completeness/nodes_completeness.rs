//! `nodes_completeness`: whether an answer over a set of nodes may be missing edges.

use ::graph::graph::reader::GraphReader;
use ::shared::{EdgeKind, Node, NodeKind};
use ::store::StoreError;

use super::{dispatch_reachable, reason_details, stored_not_indexed_count, unheld_paths, Completeness, ReasonKind};
use crate::handlers::symbols::unlinked_reference_sites;
use crate::project::IndexedProject;

/// The reasons an answer over `nodes` may be missing edges (SPEC-codegraph-server rule 46): failed references
/// carrying the nodes' distinct names, first seen first (`unresolved`), the `name_only` edges the caller counted
/// (`name-only`), the nodes rule 46's dispatch set holds (`dispatch_reachable`), by distinct name (`dynamic`), store's
/// failed-parse, needs-reindex and no-extractor files (`stored_not_indexed_count`) and the paths a sparse folder with no
/// base does not hold (`unheld_paths`) (`not-indexed`), and, when `cut_short` is given, the words after "cut short by" (`the limit of
/// 20`, `depth 2`; `cut-short`).
/// `callers_completeness` and `impact_completeness` call it. A failed store read goes to the graph's error slot
/// (`record_error`), which the answer reports as its failure; the read counts as 0 here,
/// and a failed read of a node's owners counts as no owner.
///
/// Not judged here: `incomplete-index` and `stale`, which the state the answer was read from and the files it used
/// give, are added when the answer finishes (`Completeness::add_state`, in `one_state_text` and `one_state_json`).
/// Not counted in `not-indexed` yet, because sync does not supply them: rule 46's paths the index ignores, files
/// discovery passed over (languages it does not parse) and files read only by the fallback walker. They wait on sync's
/// not-indexed counts, which store will hold as metadata keys (`Store::metadata`).
pub fn nodes_completeness<'a>(
    project: &IndexedProject,
    nodes: impl IntoIterator<Item = &'a Node>,
    name_only: usize,
    cut_short: Option<&str>,
) -> Completeness {
    let mut names: Vec<&str> = Vec::new();
    let mut dynamic: Vec<&str> = Vec::new();
    for node in nodes {
        if !names.contains(&node.name.as_str()) {
            names.push(&node.name);
        }
        if !dynamic.contains(&node.name.as_str())
            && dispatch_reachable(node.kind, node.language, node.visibility, node.is_static, || {
                owner_kinds(project, &node.id)
            })
        {
            dynamic.push(&node.name);
        }
    }
    let unresolved = counted(project, unlinked_reference_sites(project, &names).map(|sites| sites.len()));
    let failed = counted(project, stored_not_indexed_count(project.graph().store())) + unheld_paths(project);
    let mut judged = Completeness::default();
    judged.add(reason_details(ReasonKind::Unresolved, unresolved, &names));
    judged.add(reason_details(ReasonKind::NameOnly, name_only, &[]));
    judged.add(reason_details(ReasonKind::Dynamic, 0, &dynamic));
    judged.add(reason_details(ReasonKind::NotIndexed, failed, &[]));
    if let Some(words) = cut_short {
        judged.add(reason_details(ReasonKind::CutShort, 0, &[words]));
    }
    judged
}

/// The count read, or 0 with the error kept in the graph's error slot.
fn counted(project: &IndexedProject, read: Result<usize, StoreError>) -> usize {
    read.unwrap_or_else(|error| {
        project.graph().record_error(error);
        0
    })
}

/// The kinds of the nodes holding `id` by a `contains` edge, read through the graph, which keeps a failed read in its
/// error slot and answers it as none.
/// Not shared with tool-orphans' `owner_kinds`: this one reads one node's owners through the graph, only when
/// `dispatch_reachable` asks, keeping a failed read in the graph's error slot; that one batches every listed entry in
/// two reads through tool-orphans' own `OrphansStore` and returns the error.
fn owner_kinds(project: &IndexedProject, id: &str) -> Vec<NodeKind> {
    let graph = project.graph();
    let owners: Vec<String> = graph.incoming_edges(id, &[EdgeKind::Contains]).into_iter().map(|e| e.source).collect();
    graph.nodes_by_ids(&owners).into_values().map(|n| n.kind).collect()
}

//! Kind-weighted matched evidence and file-level penalties, before admission.
use super::super::gather::{entry_connection_ids, is_interface_owned_member, ExploreGather};
use super::{
    ambient_declaration_files, is_low_value_file, is_usage_edge, relevance_kind_weight,
    ExploreFileGroup,
};
use ::shared::NodeKind;
use crate::explore::diagnostics::ExploreCandidateMeta;
use ::graph::graph::reader::GraphReader;
use ::graph::graph::symbol_lookup::SymbolLookupHost;
use ::tool_support::handlers::node::is_config_leaf_node;
use ::tool_support::project::IndexedProject;
use std::collections::{HashMap, HashSet};
pub(crate) fn group_explore_files(
    project: &IndexedProject,
    g: &ExploreGather,
) -> Vec<ExploreFileGroup> {
    let entries = g
        .subgraph
        .roots
        .iter()
        .chain(&g.named_ids)
        .cloned()
        .collect::<HashSet<_>>();
    let connected = entry_connection_ids(g);
    let mut degree: HashMap<String, usize> = HashMap::new();
    for e in &g.subgraph.edges {
        if is_usage_edge(e.kind) && e.source != e.target {
            *degree.entry(e.source.clone()).or_default() += 1;
            *degree.entry(e.target.clone()).or_default() += 1;
        }
    }
    let paths = g
        .subgraph
        .nodes()
        .iter()
        .map(|n| n.file_path.clone())
        .collect::<Vec<_>>();
    let generated = project.generated_file_predicate(&paths);
    let ambient = ambient_declaration_files(project, &paths);
    let mut groups: Vec<ExploreFileGroup> = Vec::new();
    let mut peripheral: HashMap<String, f64> = HashMap::new();
    for n in g.subgraph.nodes() {
        let named_include = n.kind == NodeKind::Import
            && g.subgraph.roots.contains(&n.id)
            && n.language == ::shared::Language::Cobol;
        if n.kind == NodeKind::Export
            || (n.kind == NodeKind::Import && !named_include)
            || is_config_leaf_node(n)
        {
            continue;
        }
        let at = if let Some(at) = groups.iter().position(|x| x.path == n.file_path) {
            at
        } else {
            let low = is_low_value_file(&n.file_path);
            let is_generated = generated(&n.file_path);
            let declaration = ambient.contains(&n.file_path);
            let damped = declaration && !g.named_type_files.contains(&n.file_path);
            let penalty =
                (if is_generated { 0.3f64 } else { 1.0 }).min(if damped { 0.5 } else { 1.0 })
                    * if low { 0.5 } else { 1.0 };
            groups.push(ExploreFileGroup {
                path: n.file_path.clone(),
                nodes: Vec::new(),
                meta: ExploreCandidateMeta {
                    pinned: g.pinned.contains(&n.file_path),
                    named: false,
                    entry: false,
                    central: false,
                    spine: false,
                    low_value: low,
                    generated: is_generated,
                    ambient_declaration: declaration,
                    penalty,
                    ..Default::default()
                },
            });
            groups.len() - 1
        };
        let group = &mut groups[at];
        group.nodes.push(n.clone());
        let signature = n.kind == NodeKind::Method && is_interface_owned_member(project, n);
        let probe = g.named_ids.contains(&n.id) || entries.contains(&n.id);
        let weak = relevance_kind_weight(n.kind, signature, true)
            < relevance_kind_weight(n.kind, signature, false);
        let isolated = probe
            && weak
            && degree.get(&n.id).copied().unwrap_or(0) == 0
            && !project
                .graph()
                .incoming_edges(&n.id, &[])
                .iter()
                .chain(project.graph().outgoing_edges(&n.id, &[]).iter())
                .any(|e| is_usage_edge(e.kind));
        let weight = relevance_kind_weight(n.kind, signature, isolated);
        if g.named_ids.contains(&n.id) {
            group.meta.score += 50.0 * weight;
        } else if entries.contains(&n.id) {
            group.meta.score += 10.0 * weight;
        } else if connected.contains(&n.id) {
            group.meta.score += 3.0 * relevance_kind_weight(n.kind, signature, false);
        } else {
            *peripheral.entry(n.file_path.clone()).or_default() +=
                relevance_kind_weight(n.kind, signature, false);
        }
    }
    for group in &mut groups {
        group.meta.score = (group.meta.score
            + peripheral.get(&group.path).copied().unwrap_or(0.0).min(5.0))
            * group.meta.penalty;
        group.meta.nodes = group.nodes.len();
    }
    groups
}

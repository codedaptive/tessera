//! The entry symbols' compact caller and test coverage summary, confined to trusted focus.
use std::collections::HashSet;
use crate::shared::{Node, NodeKind};
use crate::tools::{project::IndexedProject, graph::traversal::GraphTraverser, handlers::focus::in_focus, search::scoring::is_test_file};
use super::gather::ExploreGather;

pub(crate) fn build_explore_blast(project: &IndexedProject, gather: &ExploreGather, prefixes: Option<&[String]>) -> Result<String, String> {
    let graph = project.graph();
    let traverser = GraphTraverser::new(graph);
    let mut seen = HashSet::new();
    let roots = gather.subgraph.nodes().iter().filter(|n| gather.exact_ids.contains(&n.id))
        .chain(gather.subgraph.roots.iter().filter_map(|id| gather.subgraph.get(id)))
        .filter(|n| seen.insert(n.id.clone()))
        .filter(|n| matches!(n.kind, NodeKind::Function | NodeKind::Method | NodeKind::Class | NodeKind::Interface | NodeKind::Struct | NodeKind::Union | NodeKind::Trait | NodeKind::Protocol | NodeKind::Enum | NodeKind::TypeAlias | NodeKind::Component | NodeKind::Constant | NodeKind::Variable | NodeKind::Property | NodeKind::Field))
        .take(5);
    let mut entries = Vec::new();
    for root in roots {
        let mut seen = HashSet::new();
        let callers = traverser.get_callers(&root.id, 1).into_iter().map(|c| c.node)
            .filter(|n| in_focus(&n.file_path, prefixes) && seen.insert(n.id.clone())).collect::<Vec<_>>();
        if callers.is_empty() { continue; }
        let mut files = Vec::new();
        for n in &callers { let path = n.file_path.replace('\\', "/"); if !files.contains(&path) { files.push(path); } }
        let (tests, production): (Vec<_>, Vec<_>) = files.iter().partition(|p| is_test_file(p));
        let location = if production.is_empty() { String::new() } else { format!(" in {}{}", file_list(&production, 4), more(production.len(), 4, " more")) };
        let coverage = if tests.is_empty() { indirect_tests(&traverser, &callers, prefixes) } else { format!("; tests: {}{}", file_list(&tests, 4), more(tests.len(), 4, "")) };
        entries.push(format!("- `{}` ({}:{}) — {} caller{}{}{}", root.name, root.file_path.replace('\\', "/"), root.start_line, callers.len(), if callers.len() == 1 { "" } else { "s" }, location, coverage));
    }
    if let Some(error) = graph.take_error() { return Err(error.to_string()); }
    if entries.is_empty() { return Ok(String::new()); }
    Ok(format!("**Blast radius — what depends on these (update/verify before editing)**\n\n{}\n", entries.join("\n")))
}

fn file_list(files: &[&String], cap: usize) -> String {
    files.iter().take(cap).map(|f| format!("`{f}`")).collect::<Vec<_>>().join(", ")
}
fn more(count: usize, cap: usize, suffix: &str) -> String {
    if count > cap { format!(" +{}{suffix}", count - cap) } else { String::new() }
}
fn indirect_tests(traverser: &GraphTraverser<'_>, direct: &[Node], prefixes: Option<&[String]>) -> String {
    // The fork bounds fan-in at 64 lookups and searches only caller hops two and three.
    let mut budget = 64;
    let mut visited = direct.iter().map(|n| n.id.clone()).collect::<HashSet<_>>();
    let mut frontier = direct.to_vec();
    for _ in 2..=3 {
        let mut next = Vec::new();
        let mut found = Vec::new();
        for node in frontier {
            if budget == 0 { break; }
            budget -= 1;
            for hit in traverser.get_callers(&node.id, 1) {
                let n = hit.node;
                if !in_focus(&n.file_path, prefixes) || !visited.insert(n.id.clone()) { continue; }
                let path = n.file_path.replace('\\', "/");
                if is_test_file(&path) { if !found.contains(&path) { found.push(path); } } else { next.push(n); }
            }
        }
        if !found.is_empty() {
            return format!("; tested via callers: {}{}", file_list(&found.iter().collect::<Vec<_>>(), 2), more(found.len(), 2, ""));
        }
        frontier = next;
        if frontier.is_empty() || budget == 0 { break; }
    }
    if budget == 0 { "; no test calls this directly".into() } else { format!("; no tests found within 3 caller hops{}", if prefixes.is_some() { " in focus" } else { "" }) }
}

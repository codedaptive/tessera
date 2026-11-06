//! Format a whole-repository impact radius partitioned by session focus.

use crate::shared::Node;
use crate::tools::handlers::focus::split_by_focus;

/// The fork's `formatImpact`: the headline counts all inside symbols; both sides are grouped by file in
/// first-seen order. Outside symbols follow under their own heading, never omitted from the full radius.
pub(crate) fn format_focused_impact(
    symbol: &str,
    nodes: &[Node],
    prefixes: Option<&[String]>,
) -> String {
    let (inside, outside) = split_by_focus(nodes, prefixes);
    let mut lines = vec![
        format!("**Impact: \"{symbol}\" affects {} symbols**", inside.len()),
        String::new(),
    ];
    list_by_file(&inside, &mut lines);
    if !outside.is_empty() {
        lines.push(format!("## Outside focus ({})", outside.len()));
        lines.push(String::new());
        list_by_file(&outside, &mut lines);
    }
    lines.join("\n")
}

fn list_by_file(nodes: &[Node], lines: &mut Vec<String>) {
    let mut files: Vec<(&str, Vec<&Node>)> = Vec::new();
    for node in nodes {
        match files.iter_mut().find(|(path, _)| *path == node.file_path) {
            Some((_, list)) => list.push(node),
            None => files.push((&node.file_path, vec![node])),
        }
    }
    for (path, list) in files {
        lines.push(format!("**{path}:**"));
        let names: Vec<String> = list
            .iter()
            .map(|n| format!("{}:{}", n.name, n.start_line))
            .collect();
        lines.push(names.join(", "));
        lines.push(String::new());
    }
}

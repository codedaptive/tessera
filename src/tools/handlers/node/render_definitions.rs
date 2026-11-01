//! `render_definitions`: the answer for a name with several definitions.

use crate::shared::Node;
use crate::tools::project::IndexedProject;
use crate::tools::search::js_length;
use crate::tools::text::truncate_output;

use super::render_node_section::render_node_section;

/// The UTF-16 units of bodies packed in full, leaving room under the answer limit for the head and the list.
const BODY_BUDGET: usize = 12_000;
/// The most bodies packed in full, high so that many short overloads all come whole.
const HARD_CAP: usize = 16;
/// The most of the rest listed by place.
const LIST_CAP: usize = 20;

/// The fork's answer to several definitions of `symbol`: without `include_code`, the count and every one by
/// place, with the hint to ask for the bodies; with it, as many full sections (`render_node_section`) as fit the
/// budget (always the first, at most 16), the rest listed by place with the hint to pin one with `file` or `line`.
/// Cut to the answer limit.
pub fn render_definitions(
    project: &IndexedProject,
    symbol: &str,
    matches: &[Node],
    include_code: bool,
) -> String {
    let header = format!("**{} definitions named \"{symbol}\"**", matches.len());
    let place = |n: &Node| {
        format!(
            "- `{}` ({}) — {}:{}",
            n.name, n.kind, n.file_path, n.start_line
        )
    };
    if !include_code {
        let mut out = vec![
            header,
            String::new(),
            "Re-query with `includeCode: true` to get every body in one call — no need to pick one first.".into(),
            String::new(),
        ];
        out.extend(matches.iter().map(place));
        return truncate_output(&out.join("\n"));
    }
    let mut rendered: Vec<String> = Vec::new();
    let mut listed: Vec<&Node> = Vec::new();
    let mut used = 0;
    for node in matches {
        if rendered.len() >= HARD_CAP {
            listed.push(node);
            continue;
        }
        let section = render_node_section(project, node, true);
        let length = js_length(&section);
        if rendered.is_empty() || used + length <= BODY_BUDGET {
            rendered.push(section);
            used += length;
        } else {
            listed.push(node);
        }
    }
    let more = if listed.is_empty() {
        String::new()
    } else {
        format!("; {} more listed below", listed.len())
    };
    let mut out = vec![
        header,
        format!(
            "Returning {} in full{more} — pick the one you need (no Read required).",
            rendered.len()
        ),
        String::new(),
        rendered.join("\n\n---\n\n"),
    ];
    if let Some(first) = listed.first() {
        out.extend([String::new(), "**Other definitions**".to_string()]);
        out.extend(listed.iter().take(LIST_CAP).map(|n| place(n)));
        if listed.len() > LIST_CAP {
            out.push(format!("- … +{} more", listed.len() - LIST_CAP));
        }
        let basename = first.file_path.rsplit('/').next().unwrap_or("");
        out.extend([
            String::new(),
            format!("> Need one of these in full? Call codegraph_node again with `file` (e.g. `\"{basename}\"`) or `line` — do NOT Read it."),
        ]);
    }
    truncate_output(&out.join("\n"))
}

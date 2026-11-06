//! `stale_node_section`: a symbol's section when its file changed after indexing.

use ::server_core::projects::ProjectHandle;
use ::shared::Node;
use ::graph::disk::path_within_root;
use ::tool_support::handlers::symbols::line_suffix;
use ::tool_support::project::IndexedProject;
use ::search::search::js_length;

use super::format_trail::format_trail;
use ::tool_support::handlers::node::is_config_leaf_node::is_config_leaf_node;
use ::tool_support::text::number_source_lines;

/// The most lines and UTF-16 units of a changed file served whole in place of the symbol's slice: small enough to
/// fit the answer limit with room for the head and the trail.
const WHOLE_FILE_MAX_LINES: usize = 300;
const WHOLE_FILE_MAX_CHARS: usize = 12_000;

/// The fork's `renderStaleNodeSection` (fork #1474): the indexed line range of a changed file may point at other
/// code, so no slice is shown. The location carries the fork's warning; with `include_code`, a file within 300
/// lines and 12,000 units (trailing newlines dropped) is served whole and current, numbered from 1, and anything
/// else (too big, unreadable, a configuration key) gets the notice pointing to the file mode. The trail follows.
pub fn stale_node_section(project: &IndexedProject, node: &Node, include_code: bool) -> String {
    let mut lines = vec![
        format!("**{}** ({})", node.name, node.kind),
        String::new(),
        format!(
            "**Location:** {}{} — ⚠ as of the last index sync; the file has changed on disk since, so this line may be shifted",
            node.file_path,
            line_suffix(node.start_line)
        ),
    ];
    if let Some(signature) = node.signature.as_deref().filter(|s| !s.is_empty()) {
        lines.push(format!("**Signature:** `{signature}`"));
    }
    lines.push(String::new());
    let whole = include_code
        .then(|| current_source(project, node))
        .flatten()
        .filter(|body| {
            js_length(body) <= WHOLE_FILE_MAX_CHARS
                && body.split('\n').count() <= WHOLE_FILE_MAX_LINES
        });
    match whole {
        Some(body) => {
            lines.push(format!(
                "> ⚠ `{}` changed on disk after it was last indexed, so the indexed line range for this symbol may no longer match. Showing the file's full CURRENT source instead (Read-parity — treat it as already Read):",
                node.file_path
            ));
            lines.push(String::new());
            lines.push(format!("```{}", node.language));
            lines.push(number_source_lines(&body, 1));
            lines.push("```".to_string());
        }
        None => lines.push(format!(
            "> ⚠ `{0}` changed on disk after it was last indexed — the indexed line range for this symbol no longer reliably matches, so its body is omitted rather than risk showing a different symbol's code. For current content, call codegraph_node with `file: \"{0}\"` (no symbol; `offset`/`limit` narrow it like Read), or Read the file. The change is picked up automatically on that project's next index sync.",
            node.file_path
        )),
    }
    format!("{}{}", lines.join("\n"), format_trail(project, node))
}

/// The file's current text with its trailing newlines dropped; `None` for a configuration key or a file outside
/// the root or unreadable.
fn current_source(project: &IndexedProject, node: &Node) -> Option<String> {
    if is_config_leaf_node(node) {
        return None;
    }
    let path = path_within_root(project.root(), &node.file_path)?;
    let content = String::from_utf8_lossy(&std::fs::read(path).ok()?).into_owned();
    Some(content.trim_end_matches('\n').to_string())
}

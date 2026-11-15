//! The context text for one task, composed from the tools lane's context pieces with their own defaults
//! (`ContextBuilder.buildContext`, `context/index.ts:284-351` at `4fdda779`).

use ::tool_explore::explore::context::{
    build_call_paths_section, build_low_confidence_note, build_task_context, find_relevant_context,
    format_context_as_json, format_context_as_markdown, BuildContextOptions, FindRelevantContextOptions,
};
use ::tool_node::handlers::node::node_code;
use ::tool_support::project::IndexedProject;

/// The task's context as JSON, or as markdown followed by the call-path section and, when retrieval matched
/// mostly common words, the low-confidence note. `max_nodes` of `None` keeps the retrieval's default.
pub(super) fn build_context_text(
    project: &IndexedProject,
    task: &str,
    max_nodes: Option<usize>,
    include_code: bool,
    json: bool,
) -> Result<String, String> {
    let defaults = FindRelevantContextOptions::default();
    let relevant = find_relevant_context(
        project,
        task,
        &FindRelevantContextOptions { max_nodes: max_nodes.unwrap_or(defaults.max_nodes), ..defaults },
    )?;
    let context = build_task_context(
        task,
        relevant.subgraph,
        &BuildContextOptions { include_code, ..Default::default() },
        &mut |node| Ok(node_code(project, node)),
    )?;
    if json {
        return format_context_as_json(&context);
    }
    // The generated-file check reads the store once for these paths (`context/index.ts:338-342`).
    let paths: Vec<String> = context
        .entry_points
        .iter()
        .map(|n| n.file_path.clone())
        .chain(context.subgraph.nodes().iter().map(|n| n.file_path.clone()))
        .chain(context.code_blocks.iter().map(|b| b.file_path.clone()))
        .collect();
    let markdown = format_context_as_markdown(&context, &*project.graph().generated_file_predicate(&paths));
    // The predicate reads a file it cannot load as not generated and leaves the store error here.
    if let Some(error) = project.graph().take_error() {
        return Err(error.to_string());
    }
    let note = if relevant.low_confidence {
        build_low_confidence_note(&context.entry_points)
    } else {
        String::new()
    };
    Ok(format!("{markdown}{}{note}", build_call_paths_section(&context.subgraph)))
}

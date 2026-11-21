//! The unlinked-callers note of the `callers` text answer, the same note the MCP callers answer ends with
//! (`tool_support`'s `neighbour_answer`). It reads a real store, so the validation test of the CLI graph commands
//! covers it rather than a sibling `_tests.rs`.

use super::CollectedDefinition;
use ::shared::Node;
use ::tool_support::handlers::symbols::{unlinked_callers_note, unlinked_reference_sites};
use ::tool_support::project::IndexedProject;

/// The note for the distinct names of `targets`, in order, when `command` is `callers` and some definition in
/// `collected` has no callers; empty otherwise, or when no failed reference carries those names. A store read error
/// is returned as the command's failure.
pub(super) fn unlinked_callers_text(
    project: &IndexedProject,
    command: &str,
    targets: &[Node],
    collected: &[CollectedDefinition],
) -> Result<String, String> {
    if command != "callers" || collected.iter().all(|definition| !definition.nodes.is_empty()) {
        return Ok(String::new());
    }
    let mut names: Vec<&str> = Vec::new();
    for node in targets {
        if !names.contains(&node.name.as_str()) {
            names.push(&node.name);
        }
    }
    let sites = unlinked_reference_sites(project, &names).map_err(|error| error.to_string())?;
    Ok(unlinked_callers_note(&names.join(", "), &sites))
}

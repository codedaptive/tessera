//! `tool_registry`: the tools the server serves.

use crate::server::protocol::ToolRegistry;
use crate::tools::handlers::callees::{callees_definition, handle_callees};
use crate::tools::handlers::callers::{callers_definition, handle_callers};
use crate::tools::handlers::explore::{explore_definition, handle_explore};
use crate::tools::handlers::files::{files_definition, handle_files};
use crate::tools::handlers::grep::{grep_definition, handle_grep, GrepTool};
use crate::tools::handlers::impact::{handle_impact, impact_definition};
use crate::tools::handlers::node::{handle_node, node_definition};
use crate::tools::handlers::search::{handle_search, search_definition};
use crate::tools::handlers::status::{handle_status, status_definition};

use super::explore_tool::ExploreTool;
use super::project_answer::ProjectAnswer;
use super::project_tool::ProjectTool;

/// Tools in fork listing order, including `GREP_TOOL` after files. Explore adds trusted capability text.
/// `GrepTool` selects the fork's nearest index after shared project admission; the table uses
/// `tools::project::open_indexed_project`.
pub fn tool_registry() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    let read_tools: [(&'static str, fn() -> serde_json::Value, ProjectAnswer); 5] = [
        ("codegraph_search", search_definition, handle_search),
        ("codegraph_callers", callers_definition, handle_callers),
        ("codegraph_callees", callees_definition, handle_callees),
        ("codegraph_impact", impact_definition, handle_impact),
        ("codegraph_node", node_definition, handle_node),
    ];
    for (name, definition, answer) in read_tools {
        registry.register(Box::new(ProjectTool {
            name,
            definition,
            answer,
            worktree_notice: true,
        }));
    }
    registry.register(Box::new(ExploreTool {
        project: ProjectTool {
            name: "codegraph_explore",
            definition: explore_definition,
            answer: handle_explore,
            worktree_notice: true,
        },
    }));
    registry.register(Box::new(ProjectTool {
        name: "codegraph_status",
        definition: status_definition,
        answer: handle_status,
        worktree_notice: false,
    }));
    registry.register(Box::new(ProjectTool {
        name: "codegraph_files",
        definition: files_definition,
        answer: handle_files,
        worktree_notice: true,
    }));
    registry.register(Box::new(GrepTool {
        project: ProjectTool {
            name: "codegraph_grep",
            definition: grep_definition,
            answer: handle_grep,
            worktree_notice: true,
        },
    }));
    registry
}

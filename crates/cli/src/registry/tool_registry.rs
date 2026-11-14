//! `tool_registry`: the tools the server serves.

use ::server_core::protocol::ToolRegistry;
use ::tool_blast::handlers::blast::blast_definition;
use ::tool_blast::handlers::blast::handle_blast;
use ::tool_blast::handlers::blast::BlastTool;
use ::tool_nav::handlers::callees::callees_definition;
use ::tool_nav::handlers::callees::handle_callees;
use ::tool_nav::handlers::callers::callers_definition;
use ::tool_nav::handlers::callers::handle_callers;
use ::tool_explore::handlers::explore::explore_definition;
use ::tool_explore::handlers::explore::handle_explore;
use ::tool_nav::handlers::files::files_definition;
use ::tool_nav::handlers::files::handle_files;
use ::tool_grep::handlers::grep::grep_definition;
use ::tool_grep::handlers::grep::handle_grep;
use ::tool_grep::handlers::grep::GrepTool;
use ::tool_nav::handlers::impact::handle_impact;
use ::tool_nav::handlers::impact::impact_definition;
use ::tool_node::handlers::node::handle_node;
use ::tool_node::handlers::node::node_definition;
use ::tool_orphans::handlers::orphans::handle_orphans;
use ::tool_orphans::handlers::orphans::orphans_definition;
use ::tool_orphans::handlers::orphans::OrphansTool;
use ::tool_nav::handlers::search::handle_search;
use ::tool_nav::handlers::search::search_definition;
use ::tool_status::handlers::status::handle_status;
use ::tool_status::handlers::status::status_definition;
use ::tool_suspects::handlers::suspects::handle_suspects;
use ::tool_suspects::handlers::suspects::suspects_definition;
use ::tool_suspects::handlers::suspects::SuspectsTool;

use ::tool_explore::registry::explore_tool::ExploreTool;
use ::tool_support::registry::project_answer::ProjectAnswer;
use ::tool_support::registry::project_tool::ProjectTool;

/// Tools in fork listing order, including `GREP_TOOL` after files, then blast and orphans, which the fork registers
/// as extensions after the core tools, then suspects: the fork loads extension folders by name, so `resolution`'s
/// suspects follows `queries`' grep, blast and orphans. Explore adds trusted capability text.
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
    registry.register(Box::new(BlastTool {
        project: ProjectTool {
            name: "codegraph_blast",
            definition: blast_definition,
            answer: handle_blast,
            worktree_notice: true,
        },
    }));
    registry.register(Box::new(OrphansTool {
        project: ProjectTool {
            name: "codegraph_orphans",
            definition: orphans_definition,
            answer: handle_orphans,
            worktree_notice: true,
        },
    }));
    registry.register(Box::new(SuspectsTool {
        project: ProjectTool {
            name: "codegraph_suspects",
            definition: suspects_definition,
            answer: handle_suspects,
            worktree_notice: true,
        },
    }));
    registry
}

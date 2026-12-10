//! The ten tools the Xiu contract asks for, in spec order (~/dev_docs/forge-design/charters/xiu/SPEC-ting-xiu.md,
//! as docs/MISSION-tessera-2026-10-30.md:120 names it).
use super::SpecTool;
use super::XiuOwner::{ParseCheck, Registry};

/// Spec names map to MCP names as `codegraph_` + the name with `-` turned to `_`.
pub const SPEC_TOOLS: [SpecTool; 10] = [
    SpecTool { row: "A1", spec_name: "symbol", mcp_name: "codegraph_symbol", spec_line: ":13", owner: Registry },
    SpecTool { row: "A2", spec_name: "symbols-in", mcp_name: "codegraph_symbols_in", spec_line: ":16", owner: Registry },
    SpecTool { row: "A3", spec_name: "parse-check", mcp_name: "codegraph_parse_check", spec_line: ":17", owner: ParseCheck },
    SpecTool { row: "A4", spec_name: "changed", mcp_name: "codegraph_changed", spec_line: ":18", owner: Registry },
    SpecTool { row: "B1", spec_name: "references", mcp_name: "codegraph_references", spec_line: ":22", owner: Registry },
    SpecTool { row: "B2", spec_name: "reachable", mcp_name: "codegraph_reachable", spec_line: ":27", owner: Registry },
    SpecTool { row: "B3", spec_name: "orphaned-by", mcp_name: "codegraph_orphaned_by", spec_line: ":31", owner: Registry },
    SpecTool { row: "C1", spec_name: "module-path", mcp_name: "codegraph_module_path", spec_line: ":35", owner: Registry },
    SpecTool { row: "C2", spec_name: "imports", mcp_name: "codegraph_imports", spec_line: ":36", owner: Registry },
    SpecTool { row: "C3", spec_name: "inline-check", mcp_name: "codegraph_inline_check", spec_line: ":37", owner: Registry },
];

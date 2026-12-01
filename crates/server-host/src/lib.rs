//! Server: the MCP server. JSON-RPC 2.0 over stdio, the required `projectPath`, the repo anchor, the session
//! focus, the tool allowlist, and the worktree PreToolUse hook (docs/SPEC-codegraph-server-2026-10-30.md,
//! items 4 to 8), its use of the index builder (`builder`, item 9), and maintenance (items 15 to 18).
//! The machine server also serves MCP over streamable HTTP on 127.0.0.1 (`http`; spec items 20 and 21).

pub mod builder;
pub mod control;
pub mod daemon;
pub mod engine;
pub mod hook;
pub mod housekeeping;
pub mod http;
pub mod maintenance;
pub mod pinned_open;
pub mod protocol;
pub mod proxy;
pub mod supervise;

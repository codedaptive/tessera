//! Server: the MCP server. JSON-RPC 2.0 over stdio, the required `projectPath`, the repo anchor, the session
//! focus, the tool allowlist, and the worktree PreToolUse hook (docs/SPEC-codegraph-server-2026-10-30.md,
//! items 4 to 8), its use of the index builder (`builder`, item 9), and maintenance (items 15 to 18).
//! Owned by the server lane.

pub mod allowlist;
pub mod anchor;
pub mod builder;
pub mod control;
pub mod daemon;
pub mod engine;
pub mod focus;
pub mod hook;
pub mod instructions;
pub mod lockfile;
pub mod maintenance;
pub mod projects;
pub mod protocol;
pub mod proxy;
pub mod supervise;
pub mod writer;

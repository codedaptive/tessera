//! Trusted session context supplied separately from a tool's wire arguments.

use super::FreshSync;
use crate::allowlist::ToolAllowlist;
use crate::savings::SavingsSession;
use std::any::Any;
use std::path::Path;
use std::sync::Mutex;

/// Context borrowed for one tool invocation. The session owns the slot, so neither this context nor its
/// slot reference can outlive that session. The server does not inspect or persist the stored value.
pub struct SessionCall<'a> {
    /// One initially empty slot per session. Tools lock it and store/downcast their own `Send + Sync` type;
    /// sharing the engine or project table does not share this slot with another session.
    pub session_state: &'a Mutex<Option<Box<dyn Any + Send + Sync>>>,
    /// Whether this session's engine has a builder, independent of any client-supplied argument.
    pub has_builder: bool,
    /// This session's listing and call policy, independent of wire arguments and the shared registry.
    pub allowlist: &'a ToolAllowlist,
    /// A handle that syncs a root on demand, when this session's engine has a builder to do it; `None` otherwise.
    pub fresh_sync: Option<&'a dyn FreshSync>,
    /// The index root picked for a CLI command's tool call (server spec rule 39, fourth bullet): the nearest
    /// initialized index at or above its start; `blast` and `orphans` also apply their nested-repo check.
    /// `Some` only on the CLI's control connection, set by the server's control handler; never on an MCP session and
    /// never taken from a tool's wire arguments. A tool that finds it `Some` answers from that root in place of its
    /// own selection. The type does not enforce this: `with_cli_index_root` is public, so the server keeps the field
    /// off MCP sessions by convention.
    pub cli_index_root: Option<&'a Path>,
    /// The data folder the CLI's raw `CCTING_DIR` names for a CLI command's tool call (server spec rule 39):
    /// `None` when the CLI had it unset, which resolves per root (as `OpenProjects::open_in(root, None)` does),
    /// never as the server's own setting. Always `None` on an MCP session. The tools that open an index
    /// (`answer_call`, grep) read it through tool-support's `call_data_folder` and open `cli_index_root` with
    /// `open_in(root, cli_folder)`.
    pub cli_folder: Option<&'a str>,
    /// This session's tokens-saved state (`with_savings` lends it); `None`: no session state is reachable.
    pub savings: Option<&'a dyn SavingsSession>,
}

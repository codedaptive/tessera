//! Trusted session context supplied separately from a tool's wire arguments.

use super::FreshSync;
use crate::allowlist::ToolAllowlist;
use std::any::Any;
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
}

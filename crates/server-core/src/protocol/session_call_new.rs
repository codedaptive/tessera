//! `SessionCall::new`.

use super::SessionCall;
use crate::allowlist::ToolAllowlist;
use std::any::Any;
use std::sync::Mutex;

impl<'a> SessionCall<'a> {
    /// A session context carrying the given session slot, builder flag and allowlist as they are, no fresh-sync
    /// handle (`with_fresh_sync` lends one), no CLI index root (`with_cli_index_root` lends one), no CLI data
    /// folder (`with_cli_folder` lends one) and no savings session (`with_savings` lends one).
    pub fn new(
        session_state: &'a Mutex<Option<Box<dyn Any + Send + Sync>>>,
        has_builder: bool,
        allowlist: &'a ToolAllowlist,
    ) -> SessionCall<'a> {
        SessionCall {
            session_state,
            has_builder,
            allowlist,
            fresh_sync: None,
            cli_index_root: None,
            cli_folder: None,
            savings: None,
        }
    }
}

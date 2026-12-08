//! `CommanderScan`: what `commander_scan` read from one command line.

/// The options a scan read, in order, as each one's declaration and value (`None` for a switch), and the
/// positional tokens, in order.
pub(crate) struct CommanderScan<'d> {
    pub options: Vec<(&'d str, Option<String>)>,
    pub positionals: Vec<String>,
}

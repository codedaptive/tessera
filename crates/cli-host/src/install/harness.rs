//! `Harness`: an agent harness install can wire Tessera into.

/// The harnesses install knows, in the order it detects, lists and wires them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Harness {
    Claude,
    Codex,
    Cursor,
}

impl Harness {
    pub const ALL: [Harness; 3] = [Harness::Claude, Harness::Codex, Harness::Cursor];
}

//! `InstallMode`: what install wires into each chosen harness.

/// `Skill` writes the skill file, `Mcp` the `codegraph` MCP entry, `Both` both (the `-y` default, S-193.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallMode {
    Skill,
    Mcp,
    Both,
}

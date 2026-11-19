//! `install_harness`: write the skill and wire the MCP entry for one harness, as the mode asks.

use super::{
    harness::Harness, install_env::InstallEnv, install_location::InstallLocation, install_manifest::InstallManifest,
    install_mode::InstallMode, wire_json_mcp::wire_json_mcp, wire_toml_mcp::wire_toml_mcp, write_skill::write_skill,
};
use std::io::Write;
use std::path::Path;

/// Runs the skill step (Skill or Both) and the MCP step (Mcp or Both) for `harness`; the MCP entry runs `ours`.
/// Returns the steps' errors: a failed step does not stop the other.
pub(super) fn install_harness(
    env: &InstallEnv,
    harness: Harness,
    (mode, location): (InstallMode, InstallLocation),
    ours: &Path,
    manifest: &mut InstallManifest,
    out: &mut dyn Write,
) -> Vec<String> {
    let mut errors = Vec::new();
    if mode != InstallMode::Mcp {
        let path = harness.skill_path(&env.home, &env.cwd, location);
        errors.extend(write_skill(&path, harness, manifest, out).err());
    }
    if mode != InstallMode::Skill {
        let path = harness.mcp_path(&env.home, &env.cwd, location);
        let command = ours.display().to_string();
        let wire = if harness == Harness::Codex { wire_toml_mcp } else { wire_json_mcp };
        errors.extend(wire(harness, &path, &command, manifest, out).err());
    }
    errors
}

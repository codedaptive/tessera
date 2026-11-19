//! The index builder a serving process uses.

use ::cli_support::ServeEnv;
use ::server_host::builder::BuilderOnDemand;
use ::server_host::builder::ProjectBuilder;
use ::server_host::daemon::state_dir;
use std::sync::Arc;

/// The builder of a process that serves projects (a direct session, the machine server): `env.builder_program`
/// run as `<program> builder` for the state dir `env` names (`CODEGRAPH_STATE_DIR`, else `$XDG_STATE_HOME/tessera`
/// when it is absolute, else `~/.local/state/tessera`), not started until a call needs it (`BuilderOnDemand`). None when `env` has no builder program (a test's session
/// builds nothing) or the state dir cannot be named; the process then answers from whatever indexes exist.
pub(super) fn serve_builder(env: &ServeEnv) -> Option<Arc<dyn ProjectBuilder>> {
    let program = env.builder_program.as_deref()?;
    let state = state_dir(env.state_dir.as_deref(), env.xdg_state_home.as_deref(), env.home.as_deref()).ok()?;
    Some(Arc::new(BuilderOnDemand::new(program, &state)))
}

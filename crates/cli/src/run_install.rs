//! `run_install`: `tessera install` and `tessera uninstall` from the process's environment and terminal.

use ::cli_host::{install_command, uninstall_command, InstallEnv};
use std::io::IsTerminal;

/// Runs `install_command` for `install`, else `uninstall_command`, with the environment, executable, working
/// directory and terminal that `InstallEnv::from_process` is given. An environment it cannot read is `error: <message>` on
/// stderr and exit 1, before anything is placed or removed.
pub(crate) fn run_install(command: &str, args: &[String]) -> i32 {
    let env = match InstallEnv::from_process(
        &|name| std::env::var(name).ok(),
        std::env::current_exe().ok(),
        std::env::current_dir().ok(),
        std::io::stdin().is_terminal(),
    ) {
        Ok(env) => env,
        Err(message) => {
            eprintln!("error: {message}");
            return 1;
        }
    };
    let (mut input, mut out, mut err) = (std::io::stdin().lock(), std::io::stdout(), std::io::stderr());
    if command == "install" {
        install_command(args, &env, &mut input, &mut out, &mut err)
    } else {
        uninstall_command(args, &env, &mut input, &mut out, &mut err)
    }
}

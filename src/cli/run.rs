//! The entry point for a binary: the command line to an exit code.

use super::ServeEnv;
use super::{daemon_command, glyphs_for_terminal, serve_command, worktree_hook_command};
use crate::server::protocol::ToolRegistry;
use crate::server::proxy::current_parent_pid;
use std::io::IsTerminal;

/// One-line usage, printed when no command is given.
const USAGE: &str =
    "Usage: tessera serve --mcp [--focus <dir>]... [-p <path>] | tessera daemon [--stop] | tessera worktree-hook";

/// Runs the command line `args` (without the program name) and returns the process exit code, for a binary
/// whose `main` is `std::process::exit(tessera::cli::run(std::env::args().skip(1).collect()))`. `serve` runs
/// with the process's working directory, environment (`ServeEnv`), stdio and an empty `ToolRegistry`: the
/// tools lane's registry plugs in here, and the server needs no change for it. `daemon` (alias `daemons`)
/// shows or stops the machine server. `worktree-hook` runs the hook on stdio. No command, or another one,
/// prints the usage or commander's error to stderr and gives 1.
pub fn run(args: Vec<String>) -> i32 {
    // First, before anything can take time: a launcher killed in the next moments re-parents this process,
    // and the parent-pid watchdog must compare against the parent it was started by.
    let parent_pid = current_parent_pid();
    let Some(command) = args.first() else {
        eprintln!("{USAGE}");
        return 1;
    };
    if command == "worktree-hook" {
        return worktree_hook_command(&mut std::io::stdin().lock(), &mut std::io::stdout().lock());
    }
    let env = ServeEnv::from_process(&|name| std::env::var(name).ok(), parent_pid);
    if command == "daemon" || command == "daemons" {
        let (mut out, mut err) = (std::io::stdout(), std::io::stderr());
        return daemon_command(&args[1..], &env, &glyphs_for_terminal(), &mut out, &mut err);
    }
    if command != "serve" {
        if command.starts_with('-') {
            eprintln!("error: unknown option '{command}'");
        } else {
            eprintln!("error: unknown command '{command}'");
        }
        return 1;
    }
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(e) => {
            let err = glyphs_for_terminal().err;
            eprintln!("{err} cannot read the working directory: {e}");
            return 1;
        }
    };
    let stdin = std::io::stdin();
    let interactive = stdin.is_terminal();
    let mut stderr = std::io::stderr();
    serve_command(
        &args[1..],
        &cwd,
        ToolRegistry::new(),
        &env,
        interactive,
        stdin.lock(),
        std::io::stdout(),
        &mut stderr,
    )
}

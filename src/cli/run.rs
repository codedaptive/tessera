//! The entry point for a binary: the command line to an exit code.

use super::botlink::{botlink_argv, botlink_command};
use super::ServeEnv;
use super::{
    builder_command, daemon_command, glyphs_for_terminal, serve_command, worktree_hook_command,
};
use crate::server::proxy::current_parent_pid;
use crate::shared::PROGRAM_NAME;
use crate::tools::registry::tool_registry;
use std::io::IsTerminal;

/// Runs the command line `args` (without the program name) and returns the process exit code, for a binary
/// whose `main` is `std::process::exit(tessera::cli::run(std::env::args().skip(1).collect()))`. `serve` runs
/// with the process's working directory, environment (`ServeEnv`, with this binary as the index builder's
/// program), stdio and the tools lane's registry (`tools::registry::tool_registry`), whose tools answer from
/// the projects' indexes. `daemon` (alias `daemons`)
/// shows or stops the machine server. `botlink` (also run when the binary is invoked as `tessera-botLink`,
/// `botlink_argv`) runs one MCP operation against the machine server from the working directory, printing one
/// JSON value. `worktree-hook` runs the hook on stdio. `builder` runs the index builder of the state dir on
/// stdio until stdin closes (the process the server's `BuilderClient` starts). No command, or another one,
/// prints the usage or commander's error to stderr and gives 1.
pub fn run(args: Vec<String>) -> i32 {
    // First, before anything can take time: a launcher killed in the next moments re-parents this process,
    // and the parent-pid watchdog must compare against the parent it was started by.
    let parent_pid = current_parent_pid();
    let args = botlink_argv(std::env::args().next().as_deref(), args);
    let Some(command) = args.first() else {
        eprintln!(
            "Usage: {PROGRAM_NAME} serve --mcp [--focus <dir>]... [-p <path>] | {PROGRAM_NAME} daemon [--stop] | {PROGRAM_NAME} \
botlink ping|list|call|rpc | {PROGRAM_NAME} worktree-hook | {PROGRAM_NAME} builder"
        );
        return 1;
    };
    if command == "worktree-hook" {
        return worktree_hook_command(&mut std::io::stdin().lock(), &mut std::io::stdout().lock());
    }
    let mut env = ServeEnv::from_process(&|name| std::env::var(name).ok(), parent_pid);
    env.builder_program = std::env::current_exe().ok();
    if command == "botlink" {
        let cwd = std::env::current_dir().ok();
        let (mut stdin, mut stdout) = (std::io::stdin().lock(), std::io::stdout().lock());
        return botlink_command(&args[1..], &env, cwd.as_deref(), &mut stdin, &mut stdout);
    }
    if command == "daemon" || command == "daemons" {
        let (mut out, mut err) = (std::io::stdout(), std::io::stderr());
        return daemon_command(&args[1..], &env, &glyphs_for_terminal(), &mut out, &mut err);
    }
    if command == "builder" {
        // The handles, not their locks: `run_builder` reads stdin on its own thread, so the streams are 'static.
        return builder_command(
            &env,
            std::io::stdin(),
            std::io::stdout(),
            &mut std::io::stderr(),
        );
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
        tool_registry(),
        &env,
        interactive,
        stdin.lock(),
        std::io::stdout(),
        &mut stderr,
    )
}

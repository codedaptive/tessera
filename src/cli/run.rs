//! The entry point for a binary: the command line to an exit code.

use super::botlink::{botlink_argv, botlink_command};
use super::ServeEnv;
use super::nav_commands::{nav_command, support::strip_color_flags};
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
/// stdio until stdin closes (the process the server's `BuilderClient` starts). `init`, `uninit`, `index` and
/// `sync` maintain a project's index through owner APIs. `node`, `files`, `callers`, `callees` and `impact`
/// navigate an existing index; each accepts `-h` or `--help` for command help. Colour is decided on first use
/// from process argv, not the stripped dispatch args (fork `src/bin/codegraph.ts:86-88` at `4fdda779`).
/// Every exact `--color` or `--no-color` token is removed from the dispatch args. An empty command line prints
/// usage to stderr and returns 1; an unknown command or option prints an error to stderr and returns 1.
pub fn run(args: Vec<String>) -> i32 {
    // First, before anything can take time: a launcher killed in the next moments re-parents this process,
    // and the parent-pid watchdog must compare against the parent it was started by.
    let parent_pid = current_parent_pid();
    let args = botlink_argv(std::env::args().next().as_deref(), strip_color_flags(args));
    let Some(command) = args.first() else {
        eprintln!(
            "Usage: {PROGRAM_NAME} serve --mcp [--focus <dir>]... [-p <path>] | {PROGRAM_NAME} daemon [--stop] | {PROGRAM_NAME} \
botlink ping|list|call|rpc | {PROGRAM_NAME} worktree-hook | {PROGRAM_NAME} builder | {PROGRAM_NAME} init|uninit|index|sync [path] \
| {PROGRAM_NAME} node|files|callers|callees|impact [args]"
        );
        return 1;
    };
    if command == "worktree-hook" {
        return worktree_hook_command(&mut std::io::stdin().lock(), &mut std::io::stdout().lock());
    }
    let mut env = ServeEnv::from_process(&|name| std::env::var(name).ok(), parent_pid);
    env.builder_program = std::env::current_exe().ok();
    dispatch_command(command, &args[1..], &env)
}

fn dispatch_command(command: &str, args: &[String], env: &ServeEnv) -> i32 {
    match command {
        "botlink" => {
            let cwd = std::env::current_dir().ok();
            let (mut stdin, mut stdout) = (std::io::stdin().lock(), std::io::stdout().lock());
            botlink_command(args, env, cwd.as_deref(), &mut stdin, &mut stdout)
        },
        "daemon" | "daemons" => {
            let (mut out, mut err) = (std::io::stdout(), std::io::stderr());
            daemon_command(args, env, &glyphs_for_terminal(), &mut out, &mut err)
        },
        "builder" => {
            // The handles, not their locks: `run_builder` reads stdin on its own thread, so the streams are 'static.
            builder_command(env, std::io::stdin(), std::io::stdout(), &mut std::io::stderr())
        },
        "init" | "uninit" | "index" | "sync" => run_maintenance(command, args, env),
        "serve" => run_serve(args, env),
        "node" | "files" | "callers" | "callees" | "impact" | "query" => run_navigation(command, args),
        _ => {
            if command.starts_with('-') {
                eprintln!("error: unknown option '{command}'");
            } else {
                eprintln!("error: unknown command '{command}'");
            }
            1
        },
    }
}

fn run_navigation(command: &str, args: &[String]) -> i32 {
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(error) => {
            eprintln!("{} cannot read the working directory: {error}", glyphs_for_terminal().err);
            return 1;
        }
    };
    nav_command(command, args, &cwd, &glyphs_for_terminal(),
        &mut std::io::stdout(), &mut std::io::stderr()).unwrap_or_else(|| {
        eprintln!("error: unknown command '{command}'");
        1
    })
}

fn run_maintenance(command: &str, args: &[String], env: &ServeEnv) -> i32 {
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(error) => { eprintln!("cannot read the working directory: {error}"); return 1; }
    };
    super::index_maintenance_command(command, args, &cwd, env,
        &glyphs_for_terminal(), &mut std::io::stdin().lock(),
        &mut std::io::stdout(), &mut std::io::stderr())
}

fn run_serve(args: &[String], env: &ServeEnv) -> i32 {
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
        args,
        &cwd,
        tool_registry(),
        env,
        interactive,
        stdin.lock(),
        std::io::stdout(),
        &mut stderr,
    )
}

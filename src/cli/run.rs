//! The entry point for a binary: the command line to an exit code.

use super::serve_command;
use crate::server::protocol::ToolRegistry;
use std::io::IsTerminal;

/// One-line usage, printed when no command is given.
const USAGE: &str = "Usage: tessera serve --mcp [--focus <dir>]... [-p <path>]";

/// Runs the command line `args` (without the program name) and returns the process exit code, for a binary
/// whose `main` is `std::process::exit(tessera::cli::run(std::env::args().skip(1).collect()))`. The one command is
/// `serve`, run with the process's working directory, stdio and an empty `ToolRegistry`: the tools lane's
/// registry plugs in here, and the server needs no change for it. No command, or another one, prints the
/// usage or commander's error to stderr and gives 1.
pub fn run(args: Vec<String>) -> i32 {
    let Some(command) = args.first() else {
        eprintln!("{USAGE}");
        return 1;
    };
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
            eprintln!("✗ cannot read the working directory: {e}");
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
        interactive,
        stdin.lock(),
        std::io::stdout().lock(),
        &mut stderr,
    )
}

//! `prompt_hook_command`: the hidden `prompt-hook` command's entry.

use std::io::{Read, Write};
use std::path::Path;

use ::cli_support::Glyphs;

use super::frontload::StoreProbes;
use super::index_engine::IndexEngine;
use super::prompt_hook_help::prompt_hook_help;
use super::run_prompt_hook::run_prompt_hook;

/// `prompt-hook [-h|--help]`: Claude Code's `UserPromptSubmit` hook. Takes no arguments: help on `out` and 0, or an
/// unknown option or a positional reported on `err` as commander does, with 1, all without reading `input`.
/// Otherwise reads the hook payload from `input` and front-loads CodeGraph context on `out` (`run_prompt_hook`),
/// always ending 0. `cwd` is the process's working directory; when stdin is a terminal the caller passes an empty
/// `input`, which the hook answers with nothing.
pub fn prompt_hook_command(
    args: &[String],
    cwd: &Path,
    input: &mut dyn Read,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    // Commander answers a help option before it looks at any other argument.
    if args.iter().any(|a| a == "-h" || a == "--help") {
        let _ = out.write_all(prompt_hook_help().as_bytes());
        return 0;
    }
    if let Some(arg) = args.iter().find(|a| a.starts_with('-')) {
        let _ = writeln!(err, "error: unknown option '{arg}'");
        return 1;
    }
    if !args.is_empty() {
        let _ = writeln!(
            err,
            "error: too many arguments for 'prompt-hook'. Expected 0 arguments but got {}.",
            args.len()
        );
        return 1;
    }
    let env = |name: &str| std::env::var(name).ok();
    let home = env("HOME").filter(|h| !h.is_empty()).map(Into::into).or_else(std::env::home_dir);
    run_prompt_hook(cwd, input, &env, &StoreProbes { home }, &IndexEngine, glyphs, out, err)
}

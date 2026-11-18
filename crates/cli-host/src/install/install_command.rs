//! `tessera install`: place the binary and its links, and wire the chosen harnesses.

use super::{
    choose_harnesses::choose_harnesses, install_env::InstallEnv, install_harness::install_harness,
    install_manifest::InstallManifest, install_mode::InstallMode, install_options::InstallOptions,
    link_short_name::link_short_name, load_manifest::load_manifest, parse_install_args::parse_install_args,
    pick_mode::pick_mode, place_binary::place_binary, place_link::place_link,
};
use std::io::{BufRead, Write};
use std::path::Path;

/// The link `tessera-botLink` dispatches on (cli-botlink's `BOTLINK_INVOCATION_NAME`), placed beside the binary as
/// mootx01 places its own.
const BOTLINK_NAME: &str = "tessera-botLink";

/// Places `~/.local/bin/tessera`, the `tessera-botLink` and `ts` links, the skill files and the `codegraph` MCP
/// entries, recording each in the install manifest (`install.json` in `default_state_dir`; `CODEGRAPH_STATE_DIR`
/// is not read) as it goes, and says each step on `out`; a step that finds the target taken, or is told to skip,
/// says so and places nothing. Never replaces what install did not place, nor what changed since it placed it.
/// Returns 1 for an argument error, an unreadable manifest, or when any step failed (each `error: ` on `err`; the
/// other steps still run); else 0.
pub fn install_command(
    args: &[String],
    env: &InstallEnv,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let opts = match parse_install_args(args) {
        Ok(opts) => opts,
        Err(message) => {
            let _ = writeln!(err, "error: {message}");
            return 1;
        }
    };
    if opts.help {
        let _ = write!(out, "{}", usage());
        return 0;
    }
    let path = ::server_host::daemon::default_state_dir(env.xdg_state_home.as_deref(), &env.home).join("install.json");
    let mut manifest = match load_manifest(&path) {
        Ok(manifest) => manifest.unwrap_or(InstallManifest { path, items: Vec::new() }),
        Err(message) => {
            let _ = writeln!(err, "error: {message}");
            return 1;
        }
    };
    let errors = run(&opts, env, &mut manifest, input, out);
    for message in &errors {
        let _ = writeln!(err, "error: {message}");
    }
    i32::from(!errors.is_empty())
}

fn run(opts: &InstallOptions, env: &InstallEnv, manifest: &mut InstallManifest, input: &mut dyn BufRead, out: &mut dyn Write) -> Vec<String> {
    let mut errors = Vec::new();
    let placed = place_binary(env, opts.no_place, manifest, out).unwrap_or_else(|message| {
        errors.push(message);
        None
    });
    let ours = placed.clone().unwrap_or_else(|| env.current_exe.clone());
    if let Some(placed) = &placed {
        errors.extend(place_link(&placed.with_file_name(BOTLINK_NAME), placed, manifest, out).err());
    }
    errors.extend(link_short_name(env, &ours, opts.short_name, manifest, out).err());
    path_note(env, out);
    let harnesses = choose_harnesses(env, opts, input, out);
    if harnesses.is_empty() {
        return errors;
    }
    let mode = match opts.mode {
        Some(mode) => mode,
        None if opts.yes || !env.interactive => InstallMode::Both,
        None => pick_mode(input, out),
    };
    for harness in harnesses {
        errors.extend(install_harness(env, harness, (mode, opts.location), &ours, manifest, out));
    }
    errors
}

/// Says when `~/.local/bin` is not on PATH, as mootx01 does, since `tessera` and `ts` are placed there.
fn path_note(env: &InstallEnv, out: &mut dyn Write) {
    let bin = env.home.join(".local/bin");
    if !env.path.as_deref().unwrap_or("").split(':').any(|dir| Path::new(dir) == bin) {
        let _ = writeln!(out, "note: {} is not on your PATH; add it to PATH to run the placed commands", bin.display());
    }
}

fn usage() -> String {
    let program = shared::PROGRAM_NAME;
    format!(
        "Usage: {program} install [options]\n\n\
         Places the binary in ~/.local/bin with its links, and wires it into the agent harnesses found.\n\n\
         Options:\n\
         \x20 --target <list>      harnesses to wire, comma-separated: claude, codex, cursor (default: pick)\n\
         \x20 --mode <mode>        skill, mcp or both (default: ask; both with -y or no terminal)\n\
         \x20 --location <where>   global (home) or local (this project, for Claude); default global\n\
         \x20 --no-place           use the running binary where it is; do not copy it to ~/.local/bin\n\
         \x20 --short-name         link ts even when another program named ts is on PATH\n\
         \x20 -y, --yes            no prompts: every detected harness, mode both\n\
         \x20 -h, --help           show this help\n"
    )
}

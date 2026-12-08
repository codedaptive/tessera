//! Traces a git call to the code that asks it, by its arguments.
use super::Attribution;

/// The argument starts of crates/vcs's own two calls: `ls-files` under `--literal-pathspecs`, and
/// `config --bool core.sparseCheckout`. ccvcslib (the tag Cargo.toml:53 pins) runs neither, so they are crates/vcs's
/// while the scanned source holds a production crates/vcs git spawn.
const CRATES_VCS_CALLS: [&[&str]; 2] =
    [&["--literal-pathspecs", "ls-files"], &["config", "--bool", "core.sparseCheckout"]];

/// The git subcommands that write the repository whatever follows them. `worktree` writes unless it is
/// `worktree list`, and `hash-object` writes with `-w`: is_write decides those two.
const WRITE_SUBCOMMANDS: [&str; 6] = ["add", "commit", "checkout", "update-index", "init", "clone"];

/// The read subcommands counted as ccvcslib's: the reads ccvcslib v0.2.1 ran. The tag Cargo.toml:53 pins runs more
/// (`sparse-checkout list`, for one), which read as Unattributed here. Its `worktree list --porcelain`
/// (git_sibling_working_copies.rs:15) is a read; is_write takes its `worktree add`, `worktree remove` and
/// `hash-object -w` as writes.
const CCVCSLIB_READS: [&str; 14] = [
    "rev-parse", "ls-files", "ls-tree", "ls-remote", "status", "diff", "show", "cat-file", "hash-object", "config",
    "check-ignore", "worktree", "rev-list", "merge-base",
];

/// CratesVcs when `crates_vcs` (the scanned source holds a production crates/vcs git spawn) and `args` start as one of
/// crates/vcs's own calls; else Write with the subcommand when the call writes; else Ccvcslib with the subcommand
/// when it is a read ccvcslib runs; else Unattributed. The subcommand is the first
/// argument after the global options ccvcslib passes: each `-c <value>` pair and `--literal-pathspecs` (its
/// git_track_paths_with_kinds.rs:62 runs `-c core.autocrlf=false --literal-pathspecs add`).
pub fn attribute_git_call(args: &[String], crates_vcs: bool) -> Attribution {
    if crates_vcs
        && CRATES_VCS_CALLS
            .iter()
            .any(|start| args.len() >= start.len() && start.iter().zip(args).all(|(s, a)| *s == a.as_str()))
    {
        return Attribution::CratesVcs;
    }
    let mut rest = args.iter().map(String::as_str);
    let subcommand = loop {
        match rest.next() {
            Some("-c") => {
                rest.next();
            }
            Some("--literal-pathspecs") => {}
            other => break other,
        }
    };
    let tail: Vec<&str> = rest.collect();
    match subcommand {
        Some(name) if is_write(name, &tail) => Attribution::Write(name.to_string()),
        Some(name) if CCVCSLIB_READS.contains(&name) => Attribution::Ccvcslib(name.to_string()),
        _ => Attribution::Unattributed,
    }
}

/// Whether git `subcommand` with the arguments after it, `tail`, writes the repository.
fn is_write(subcommand: &str, tail: &[&str]) -> bool {
    match subcommand {
        "worktree" => tail.first() != Some(&"list"),
        "hash-object" => tail.contains(&"-w"),
        other => WRITE_SUBCOMMANDS.contains(&other),
    }
}

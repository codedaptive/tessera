//! `project_help`: the help texts of `project` and its subcommands.

use ::shared::PROGRAM_NAME;

/// The project help after its usage line, one entry per line. Commander wraps the pin description at 80 columns
/// and indents the rest under the description column (the longest term plus 4).
const PROJECT_HELP_BODY: [&str; 14] = [
    "",
    "List, pin, unpin or unregister the projects CodeGraph manages",
    "",
    "Options:",
    "  -h, --help      display help for command",
    "",
    "Commands:",
    "  list [options]  List registered projects",
    "  pin <path>      Keep a project open in the CodeGraph MCP server (never",
    "                  idle-released)",
    "  unpin <path>    Let a pinned project be idle-released again",
    "  remove <path>   Unregister a project (deletes nothing)",
    "  help [command]  display help for command",
    "",
];

/// What Commander 14 prints for the fork's `project --help` (None) or `project <subcommand> --help` (`list`, `pin`,
/// `unpin`, `remove`; any other name gets the project's help), at 80 columns (fork `extension.ts:35-72` at
/// `4fdda779`), with this binary's name where the fork prints `codegraph`.
pub(crate) fn project_help(subcommand: Option<&str>) -> String {
    let leaf = |name: &str, description: &str| {
        format!(
            "Usage: {PROGRAM_NAME} project {name} [options] <path>\n\n{description}\n\nOptions:\n  -h, --help  display \
             help for command\n"
        )
    };
    match subcommand {
        Some("list") => format!(
            "Usage: {PROGRAM_NAME} project list [options]\n\nList registered projects\n\nOptions:\n  -j, --json  Output \
             as JSON\n  -h, --help  display help for command\n"
        ),
        Some("pin") => leaf("pin", "Keep a project open in the CodeGraph MCP server (never idle-released)"),
        Some("unpin") => leaf("unpin", "Let a pinned project be idle-released again"),
        Some("remove") => leaf("remove", "Unregister a project (deletes nothing)"),
        _ => format!("Usage: {PROGRAM_NAME} project [options] [command]\n{}", PROJECT_HELP_BODY.join("\n")),
    }
}

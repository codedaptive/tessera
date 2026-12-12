use super::super::commander_options::commander_options;
use super::orphans_cli_args::OrphansCliArgs;

const BASE: &str = "-b, --base <ref>";
const JSON: &str = "--json";
const PATH: &str = "-p, --path <path>";
const HELP: &str = "-h, --help";

pub(crate) const ORPHANS_OPTIONS: [(&str, &str); 4] = [
    (BASE, "Git ref the branch is compared against, e.g. \"origin/main\" or a tag (required)"),
    (JSON, "Output as JSON"),
    (PATH, "Project path (default: the nearest indexed project at or above the current directory)"),
    (HELP, "display help for command"),
];

pub(crate) fn parse_orphans_cli_args(args: &[String]) -> Result<Option<OrphansCliArgs>, String> {
    let mut parsed = OrphansCliArgs::default();
    for (declaration, value) in commander_options(&ORPHANS_OPTIONS.map(|(term, _)| term), "orphans", args)? {
        match declaration {
            HELP => return Ok(None),
            BASE => parsed.base = value,
            PATH => parsed.path = value,
            _ => parsed.json = true,
        }
    }
    Ok(Some(parsed))
}

use super::super::commander_options::commander_options;

const HELP: &str = "-h, --help";

pub(crate) const BLAST_OPTIONS: [(&str, &str); 6] = [
    (
        "-b, --base <ref>",
        "Git ref to compare against, e.g. \"origin/main\" or a tag (default: the uncommitted changes against HEAD, or the last commit when the tree is clean)",
    ),
    ("-d, --depth <n|all>", "How many dependent hops to walk, or \"all\" for the full closure (default: 2)"),
    ("-f, --format <text|json|markdown>", "Output format (default: text)"),
    ("-p, --path <path>", "Project path (default: the nearest indexed project at or above the current directory)"),
    ("--strict", "Leave out dependents reached only through name-matched (questionable) call edges instead of marking them"),
    (HELP, "display help for command"),
];

pub(crate) fn refuse_blast_args(args: &[String]) -> Result<bool, String> {
    let options = commander_options(&BLAST_OPTIONS.map(|(term, _)| term), "blast", args)?;
    Ok(options.iter().any(|(term, _)| *term == HELP))
}

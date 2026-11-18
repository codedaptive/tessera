//! `help_route`: what the program-help words ask for.

/// What a help word asks for: the program help, or one command's own help.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum HelpRoute<'a> {
    /// `--help`, `-h` or a bare `help`: `cli_support::program_help()` on stdout, exit 0, or 1 when stdout refuses the write.
    Program,
    /// `help <cmd>`: `<cmd> --help`, as commander's help command dispatches it (an unknown `<cmd>` is the unknown
    /// command error).
    Command(&'a str),
}

/// The help `command` with `args` asks for, or `None` for a word that is not a help word. Only the first word counts:
/// `node --help` is `node`'s own help, not this route.
pub(crate) fn help_route<'a>(command: &str, args: &'a [String]) -> Option<HelpRoute<'a>> {
    match command {
        "--help" | "-h" => Some(HelpRoute::Program),
        "help" => Some(args.first().map_or(HelpRoute::Program, |name| HelpRoute::Command(name.as_str()))),
        _ => None,
    }
}

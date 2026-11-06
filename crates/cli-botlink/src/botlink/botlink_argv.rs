//! `tessera-botLink`: the botlink command by the name the binary is invoked as.

/// The invocation name that runs `botlink`, as mootx01's `mootx01-botLink` (capital L included): a link of
/// that name to the `tessera` binary is the whole surface a cloud agent is given.
const BOTLINK_INVOCATION_NAME: &str = "tessera-botLink";

/// The command line `run` dispatches on, given the program's `argv0` and `args` (after it), as mootx01's
/// argv0 dispatch: invoked as `tessera-botLink` (any directory), `botlink` is put first, unless `args`
/// already start with it; any other name leaves `args` as they are.
pub fn botlink_argv(argv0: Option<&str>, args: Vec<String>) -> Vec<String> {
    let invoked = argv0.map(|path| path.rsplit('/').next().unwrap_or(path));
    if invoked != Some(BOTLINK_INVOCATION_NAME) || args.first().is_some_and(|a| a == "botlink") {
        return args;
    }
    std::iter::once("botlink".to_string()).chain(args).collect()
}

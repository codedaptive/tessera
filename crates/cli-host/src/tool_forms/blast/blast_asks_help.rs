use super::super::commander_options::commander_options;
use super::blast_options::{BLAST_OPTIONS, HELP};

pub(crate) fn blast_asks_help(args: &[String]) -> Result<bool, String> {
    let options = commander_options(&BLAST_OPTIONS.map(|(term, _)| term), "blast", args)?;
    Ok(options.iter().any(|(term, _)| *term == HELP))
}

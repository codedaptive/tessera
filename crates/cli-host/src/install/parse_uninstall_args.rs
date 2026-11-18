//! `parse_uninstall_args`: `uninstall`'s command line.

use super::uninstall_options::UninstallOptions;

/// Reads `-y`/`--yes` and `-h`/`--help`; anything else is an error (the message after `error: `).
pub(super) fn parse_uninstall_args(args: &[String]) -> Result<UninstallOptions, String> {
    let mut opts = UninstallOptions { yes: false, help: false };
    for arg in args {
        match arg.as_str() {
            "-y" | "--yes" => opts.yes = true,
            "-h" | "--help" => opts.help = true,
            _ => return Err(format!("unknown option '{arg}'")),
        }
    }
    Ok(opts)
}

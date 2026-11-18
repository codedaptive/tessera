//! `UninstallOptions`: `uninstall`'s parsed arguments.

/// `yes` is `-y`/`--yes` (no question asked), `help` is `-h`/`--help`.
pub(super) struct UninstallOptions {
    pub yes: bool,
    pub help: bool,
}

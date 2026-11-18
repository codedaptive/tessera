//! `InstallOptions`: `install`'s parsed arguments.

use super::{harness::Harness, install_location::InstallLocation, install_mode::InstallMode};

/// `targets` is `--target`'s list (None: pick from the detected harnesses), `mode` is `--mode` (None: `-y` or a
/// non-interactive run means `Both`, else ask), `yes` is `-y`/`--yes`, `no_place` is `--no-place`, `short_name` is
/// `--short-name`, `help` is `-h`/`--help`.
pub struct InstallOptions {
    pub targets: Option<Vec<Harness>>,
    pub mode: Option<InstallMode>,
    pub location: InstallLocation,
    pub yes: bool,
    pub no_place: bool,
    pub short_name: bool,
    pub help: bool,
}

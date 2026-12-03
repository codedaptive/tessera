//! `UNATTENDED_PROGRAM_NAME` is the one command name the spec sets, `ccting` (docs/MISSION), a bare command name.

use super::UNATTENDED_PROGRAM_NAME;

#[test]
fn zut_it_names_ccting() {
    assert_eq!(UNATTENDED_PROGRAM_NAME, "ccting");
}

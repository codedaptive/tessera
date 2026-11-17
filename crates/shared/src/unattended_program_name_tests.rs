//! `UNATTENDED_PROGRAM_NAME` is the product's own name (S-171 item 3), a bare command name.

use super::UNATTENDED_PROGRAM_NAME;

#[test]
fn zut_it_names_tessera_not_the_short_command() {
    assert_eq!(UNATTENDED_PROGRAM_NAME, "tessera");
}

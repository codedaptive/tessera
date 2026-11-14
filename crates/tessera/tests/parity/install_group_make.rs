//! A sandbox Makefile whose `zone-test-one` acts only when the caller passes `GROUP=integration`: it appends
//! `<GROUP> <CARGO_TEST_ARGS>` to `<root>/make.log`, then runs the sandbox's stand-in for the Rust step. Any other
//! GROUP (or none) fails the make and logs nothing: the real target would run no test then.
use std::fs;
use std::path::Path;

const MAKEFILE: &str = "zone-test-one:\n\
\t@[ \"$(GROUP)\" = integration ] || { echo \"stand-in: GROUP=integration not passed (GROUP=$(GROUP))\" >&2; exit 1; }\n\
\t@echo \"$(GROUP) $(CARGO_TEST_ARGS)\" >>make.log\n\
\t@sh zone-stand-in.sh \"$(CARGO_TEST_ARGS)\"\n";

pub fn install_group_make(root: &Path) {
    fs::write(root.join("Makefile"), MAKEFILE).unwrap();
}

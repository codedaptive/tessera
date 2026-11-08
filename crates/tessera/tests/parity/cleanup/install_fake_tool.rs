//! Writes the fake tool adapter into the sandbox, and the stand-in for the repo's Makefile: the scripts call
//! crates/tessera/tests/parity/tool/tool.sh, and `make zone-test-one` runs the stand-in for the Rust steps.
use std::fs;
use std::path::Path;

const MAKEFILE: &str = "zone-test-one:\n\t@sh zone-stand-in.sh \"$(CARGO_TEST_ARGS)\"\n";

pub fn install_fake_tool(root: &Path) {
    fs::create_dir_all(root.join("crates/tessera/tests/parity/tool")).unwrap();
    fs::write(
        root.join("crates/tessera/tests/parity/tool/tool.sh"),
        include_str!("fixtures/fake_tool.sh"),
    )
    .unwrap();
    fs::write(
        root.join("zone-stand-in.sh"),
        include_str!("fixtures/zone_stand_in.sh"),
    )
    .unwrap();
    fs::write(root.join("Makefile"), MAKEFILE).unwrap();
}

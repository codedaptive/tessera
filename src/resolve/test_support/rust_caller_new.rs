//! `RustCaller::new`: a fixed crate of small Rust files passed through the parsing kernel.

use super::rust_project::rust_project;
use super::RustCaller;

/// `src/caller.rs`, by line: 1-4 its `use`s (`take`; `other` renamed `renamed`; the variant `Mode::Fast`; std's
/// `Display`), 5 `fn local`, 6 `fn f(shadow: fn())`, whose body calls 7 `take`, 8 `other`, 9 `private_helper`,
/// 10 `local`, 11 `renamed`, 12 `shadow`, reads 13 `Fast` (column 12), calls 14 `crate::util::other` (`other` at
/// column 25) and reads 15 `Slow` (column 12); 17 `struct Thing`, 18 `impl Display for Thing` (`Display` at column 5).
const CALLER: &str = concat!(
    "use crate::util::take;\n",
    "use crate::util::other as renamed;\n",
    "use crate::models::Mode::Fast;\n",
    "use std::fmt::Display;\n",
    "fn local() {}\n",
    "fn f(shadow: fn()) {\n",
    "    take();\n",
    "    other();\n",
    "    private_helper();\n",
    "    local();\n",
    "    renamed();\n",
    "    shadow();\n",
    "    let x = Fast;\n",
    "    let y = crate::util::other();\n",
    "    let z = Slow;\n",
    "}\n",
    "struct Thing;\n",
    "impl Display for Thing {}\n",
);

impl RustCaller {
    pub(crate) fn new() -> Self {
        let ctx = rust_project(&[
            ("Cargo.toml", "[package]\nname = \"app\"\n"),
            (
                "src/lib.rs",
                "pub mod util;\npub mod models;\npub mod caller;\n",
            ),
            (
                "src/util.rs",
                "pub fn take() {}\nfn private_helper() {}\npub fn other() {}\n",
            ),
            (
                "src/models.rs",
                "pub enum Mode { Fast, Slow }\npub fn other() {}\n",
            ),
            ("src/caller.rs", CALLER),
        ]);
        RustCaller { ctx }
    }
}

//! Fork rust-enum-variant-reference.test.ts (#2328), the typed-receiver part `rust_enum_variant_reference.rs` leaves
//! out: the associated-function positive target control (fork `it` at 228-262, "an associated const or function read
//! through a type is not a variant path"). `rust_enum_variant_reference.rs` holds that suite's reference contracts;
//! this file holds the call-target control: `Limits::new()` and `Limits::new` link the function `new`, never the type,
//! and `Limits::MAX`, `Mode::ALL` and `Self::ALL` are no variant reference. Fixture as in the fork's `it`.
//! `referencers` is the fork's helper, the `file:name` of each reference source, sorted.

use crate::support::e2e::Graph;
use ::shared::EdgeKind;
use ::shared::NodeKind;

const MODE: &str = "pub enum Mode {\n    A,\n    B,\n    C(u8),\n    D { x: u8 },\n}\n\npub fn takes(_m: Mode) {}\n\npub fn current() -> Mode { Mode::B }\n";

/// The `file:name` of each source with a `references` edge to the enum `name` of `file`, sorted and once each.
fn referencers(g: &Graph, file: &str, name: &str) -> Vec<String> {
    let id = &g.node_in(file, name).id;
    let mut out: Vec<String> = g
        .into_node(id, &[EdgeKind::References])
        .into_iter()
        .map(|(_, n)| format!("{}:{}", n.file_path, n.name))
        .collect();
    out.sort();
    out.dedup();
    out
}

#[test]
fn rit_an_associated_const_or_function_read_through_a_type_is_not_a_variant_path_and_links_the_function(
) {
    // fork :228-262: `Limits::MAX` (cap), `Mode::ALL` (all), `Limits::new()` and `Limits::new` (make). Only the variants
    // reference `Mode`; `Limits` is referenced by nothing; `make` links `Limits::new` (the function), and nothing else:
    // called, and passed as a value (the kernel at e338c283 extracts `let _f = Limits::new` as a reference; fork
    // e338c283 rust-enum-variant-reference.test.ts:257-262, #3254).
    let mode = format!(
        "{MODE}\nimpl Mode {{\n    pub const ALL: [u8; 2] = [0, 1];\n    pub fn count() -> usize {{ Self::ALL.len() }}\n}}\n"
    );
    let g = Graph::index(&[
        ("Cargo.toml", "[package]\nname = \"repro\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        ("src/lib.rs", "pub mod mode;\npub mod limits;\npub mod user;\n"),
        ("src/mode.rs", mode.as_str()),
        (
            "src/limits.rs",
            "pub struct Limits;\n\nimpl Limits {\n    pub const MAX: u8 = 3;\n    pub fn new() -> Self { Limits }\n}\n",
        ),
        (
            "src/user.rs",
            "use crate::limits::Limits;\nuse crate::mode::Mode;\n\npub fn cap() -> u8 {\n    Limits::MAX\n}\n\npub fn all() -> usize {\n    Mode::ALL.len()\n}\n\npub fn make() {\n    let _l = Limits::new();\n    let _f = Limits::new;\n}\n",
        ),
    ]);
    // Only the variants reference `Mode`: the enum's own `count` and every reader of `Mode::ALL` / `Limits::MAX` stay off.
    assert_eq!(
        referencers(&g, "src/mode.rs", "Mode"),
        ["src/mode.rs:current", "src/mode.rs:takes"]
    );
    assert_eq!(
        referencers(&g, "src/limits.rs", "Limits"),
        Vec::<String>::new()
    );
    // `Limits::new` links the function, not the type: called (`Limits::new()`) and read as a value (`Limits::new`).
    let mut make = g
        .out_of(
            |n| n.file_path == "src/user.rs" && n.kind == NodeKind::Function && n.name == "make",
            &[],
        )
        .into_iter()
        .map(|(e, t)| format!("{}:{}", e.kind.as_str(), t.qualified_name))
        .collect::<Vec<String>>();
    make.sort();
    assert_eq!(make, ["calls:Limits::new", "references:Limits::new"]);
}

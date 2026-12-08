//! Confidence of Rust path and scope resolutions through a real store.

use super::{check, store_found, Row};

#[test]
fn zit_confidence_rust() {
    let rows: &[Row] = &[
        Row {
            method: "Import", case: "crate-relative module path", value: 0.9, by: "import",
            fork: "IR:4003", rust: "r/driver/via_rust_path.rs:24",
            files: &[("Cargo.toml", "[package]\nname = \"app\"\n"), ("src/lib.rs", "pub mod util;\npub mod caller;\n"), ("src/util.rs", "pub fn take() {}\n"), ("src/caller.rs", "pub fn call() { crate::util::take(); }\n")],
            from: "src/caller.rs", target: "take", imports: false,
        },
        Row {
            method: "Import", case: "renamed use-bound function", value: 0.9, by: "import",
            fork: "NM:11078", rust: "r/rust/scope/match_rust_use_bound_name.rs:134",
            files: &[("Cargo.toml", "[package]\nname = \"app\"\n"), ("src/lib.rs", "pub mod util;\npub mod caller;\n"), ("src/util.rs", "pub fn take() {}\n"), ("src/caller.rs", "use crate::util::take as consume;\npub fn call() { consume(); }\n")],
            from: "src/caller.rs", target: "take", imports: false,
        },
        Row {
            method: "QN", case: "Self path to same-file method", value: 0.9, by: "qualified-name",
            fork: "NM:11794", rust: "r/rust/paths/match_rust_self_path.rs:58",
            files: &[("Cargo.toml", "[package]\nname = \"app\"\n"), ("src/lib.rs", "pub struct Error;\nimpl Error { pub fn new() -> Self { Error } pub fn make() -> Self { Self::new() } }\n")],
            from: "src/lib.rs", target: "Error::new", imports: false,
        },
        Row {
            method: "QN", case: "Self path to method in another file", value: 0.8, by: "qualified-name",
            fork: "NM:11794", rust: "r/rust/paths/match_rust_self_path.rs:51",
            files: &[("Cargo.toml", "[package]\nname = \"app\"\n"), ("src/lib.rs", "pub mod error;\npub mod make;\n"), ("src/error.rs", "pub struct Error;\nimpl Error { pub fn new() -> Self { Error } }\n"), ("src/make.rs", "use crate::error::Error;\nimpl Error { pub fn make() -> Self { Self::new() } }\n")],
            from: "src/make.rs", target: "Error::new", imports: false,
        },
        Row {
            method: "Import", case: "self-relative module path", value: 0.9, by: "import",
            fork: "IR:4003", rust: "r/driver/via_rust_path.rs:24",
            files: &[("Cargo.toml", "[package]\nname = \"app\"\n"), ("src/lib.rs", "pub mod util;\npub fn call() { self::util::take(); }\n"), ("src/util.rs", "pub fn take() {}\n")],
            from: "src/lib.rs", target: "take", imports: false,
        },
        Row {
            method: "Import", case: "super-relative module path", value: 0.9, by: "import",
            fork: "IR:4003", rust: "r/driver/via_rust_path.rs:24",
            files: &[("Cargo.toml", "[package]\nname = \"app\"\n"), ("src/lib.rs", "pub mod util;\npub mod caller;\n"), ("src/util.rs", "pub fn take() {}\n"), ("src/caller.rs", "pub fn call() { super::util::take(); }\n")],
            from: "src/caller.rs", target: "take", imports: false,
        },
        Row {
            method: "IM", case: "trait-provided method", value: 0.85, by: "instance-method",
            fork: "NM:13311", rust: "r/rust/calls/rust_provided_method.rs:44",
            files: &[("src/lib.rs", "pub trait Show { fn show(&self) {} }\npub struct Item;\nimpl Show for Item {}\npub fn call(item: Item) { item.show(); }\n")],
            from: "src/lib.rs", target: "Show::show", imports: false,
        },
        Row {
            method: "IM", case: "trait object method", value: 0.9, by: "instance-method",
            fork: "NM:13420", rust: "r/rust/calls/rust_traits_method_call.rs:44",
            files: &[("src/lib.rs", "pub trait Show { fn show(&self); }\npub fn call(item: &dyn Show) { item.show(); }\n")],
            from: "src/lib.rs", target: "Show::show", imports: false,
        },
        Row {
            method: "IM", case: "outside type project trait impl", value: 0.85, by: "instance-method",
            fork: "NM:13463", rust: "r/rust/calls/rust_outside_type_call.rs:111",
            files: &[("Cargo.toml", "[package]\nname = \"app\"\nversion = \"0.1.0\"\n[dependencies]\nnetlib = \"1\"\n"), ("src/lib.rs", "pub mod doc;\npub mod caller;\n"), ("src/doc.rs", "pub trait Documentable {\n    fn to_doc(self) -> u8;\n}\nimpl Documentable for netlib::EcoString {\n    fn to_doc(self) -> u8 { 0 }\n}\n"), ("src/caller.rs", "use crate::doc::Documentable;\nuse netlib::EcoString;\npub fn call(value: EcoString) {\n    value.to_doc();\n}\n")],
            from: "src/caller.rs", target: "EcoString::to_doc", imports: false,
        },
        Row {
            method: "IM", case: "typed value inherent method", value: 0.9, by: "instance-method",
            fork: "NM:13564", rust: "r/rust/calls/rust_named_type_call.rs:109",
            files: &[("src/lib.rs", "pub struct Item;\nimpl Item { pub fn show(&self) {} }\npub fn call(item: Item) { item.show(); }\n")],
            from: "src/lib.rs", target: "Item::show", imports: false,
        },
        Row {
            method: "IM", case: "alias inherent method", value: 0.9, by: "instance-method",
            fork: "NM:13548", rust: "r/rust/calls/rust_named_type_call.rs:70",
            files: &[("src/lib.rs", "pub struct Item<T>(T);\npub type TypedItem = Item<u8>;\nimpl TypedItem { pub fn show(&self) {} }\npub fn call(item: TypedItem) { item.show(); }\n")],
            from: "src/lib.rs", target: "TypedItem::show", imports: false,
        },
        Row {
            method: "IM", case: "derived trait method", value: 0.85, by: "instance-method",
            fork: "NM:29663", rust: "r/rust/calls/rust_derived_trait_method.rs:56",
            files: &[("src/lib.rs", "pub trait TypedPath {\n    fn with_query_params(self, q: u8) -> u8\n    where\n        Self: Sized,\n    {\n        q\n    }\n}\n\n#[derive(TypedPath, Debug)]\npub struct UsersShow {\n    pub id: u32,\n}\n\npub fn derived() -> u8 {\n    UsersShow { id: 1 }.with_query_params(2)\n}\n")],
            from: "src/lib.rs", target: "TypedPath::with_query_params", imports: false,
        },
        Row {
            method: "QN", case: "self method", value: 0.9, by: "qualified-name",
            fork: "NM:29409", rust: "r/rust/receivers/match_rust_self_call.rs:89",
            files: &[("src/lib.rs", "pub struct Item;\nimpl Item { pub fn show(&self) {} pub fn call(&self) { self.show(); } }\n")],
            from: "src/lib.rs", target: "Item::show", imports: false,
        },
        Row {
            method: "IM", case: "alias impl fallback", value: 0.85, by: "instance-method",
            fork: "NM:13598", rust: "r/rust/calls/rust_type_method_fallback.rs:25",
            files: &[("src/lib.rs", "pub struct Item<T>(T);\npub type TypedItem = Item<u8>;\nimpl TypedItem { pub fn show(&self) {} }\npub fn call(item: Item<u8>) { item.show(); }\n")],
            from: "src/lib.rs", target: "TypedItem::show", imports: false,
        },
        Row {
            method: "IM", case: "Pin pointee through as_mut", value: 0.9, by: "instance-method",
            fork: "NM:29544", rust: "r/rust/receivers/rust_lent_call.rs:103",
            files: &[("src/lib.rs", "use std::pin::Pin;\npub struct Sleep;\nimpl Sleep { pub fn reset(self: Pin<&mut Self>, at: u64) {} }\npub fn call(mut sleep: Pin<Box<Sleep>>) { sleep.as_mut().reset(1); }\n")],
            from: "src/lib.rs", target: "Sleep::reset", imports: false,
        },
        Row {
            method: "IM", case: "outside trait alias path", value: 0.9, by: "instance-method",
            fork: "none (Rust-only form; question for the designer)", rust: "r/rust/paths/match_rust_trait_path.rs:54",
            files: &[("src/lib.rs", "use std::borrow::Borrow as Borrowed;\npub struct Item;\nimpl std::borrow::Borrow<str> for Item {\n    fn borrow(&self) -> &str { \"item\" }\n}\npub fn call(item: Item) {\n    Borrowed::borrow(&item);\n}\n")],
            from: "src/lib.rs", target: "Item::borrow", imports: false,
        },
    ];
    check(rows, store_found);
}

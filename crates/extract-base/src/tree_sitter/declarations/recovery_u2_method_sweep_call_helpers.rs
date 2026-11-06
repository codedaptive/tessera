//! Recovery U2, method sweep: the pinned call-name helpers (f2b04c92 tree-sitter.ts:497-629) on the decisions
//! execution/recovery_u3_receiver_controls.rs does not reach. stripRustTurbofish (537-555) with nested brackets and an
//! arrow inside the arguments, and on a call receiver (6215-6221); the Swift wrappers (509-528, 601-615) on a callee,
//! a receiver, the left edge of an inner call, and an implicit member's leading dot; isUnresolvedTsJsChain (623-629)
//! with an optional chain and with chains rooted at `this`, a call or parentheses.

use super::native_fixture::Native;
use super::observe::{extract_checked, refs_from};
use ::shared::EdgeKind;
use ::shared::Language;

fn rust_calls(source: &str) -> Vec<String> {
    let mut native = Native::new("rust", Language::Rust);
    native.functions = &["function_item"];
    calls_of_f("src/test.rs", source, &native)
}

fn swift_calls(source: &str) -> Vec<String> {
    let mut native = Native::new("swift", Language::Swift);
    native.functions = &["function_declaration"];
    calls_of_f("src/test.swift", source, &native)
}

fn typescript_calls(source: &str) -> Vec<String> {
    let mut native = Native::new("typescript", Language::Typescript);
    native.functions = &["function_declaration"];
    calls_of_f("src/test.ts", source, &native)
}

/// The calls the function `f` records, sorted.
fn calls_of_f(path: &str, source: &str, native: &Native) -> Vec<String> {
    let result = extract_checked(path, source, native);
    refs_from(&result, "f", EdgeKind::Calls).into_iter().map(String::from).collect()
}

// Guard (tree-sitter.ts:537-555, 6436-6438): turbofish brackets nest, so `::<Vec<u8>>` is dropped whole.
#[test]
fn guard_recovery_u2_a_nested_turbofish_is_dropped_whole_from_a_path_callee() {
    assert_eq!(rust_calls("fn f() { Vec::<Vec<u8>>::new(); }"), ["Vec::new"]);
}

// Guard (tree-sitter.ts:537-555): the `>` of a `->` closes no turbofish, so a function type argument is dropped whole.
#[test]
fn guard_recovery_u2_an_arrow_inside_a_turbofish_closes_nothing() {
    assert_eq!(rust_calls("fn f() { Vec::<fn() -> u8>::new(); }"), ["Vec::new"]);
}

// Guard (tree-sitter.ts:6215-6234): a path call receiver keeps its callee without its turbofish, re-encoded as
// `Vec::new().len`, and the inner call is its own reference.
#[test]
fn guard_recovery_u2_a_turbofish_path_receiver_is_re_encoded_without_it() {
    assert_eq!(rust_calls("fn f() { Vec::<u8>::new().len(); }"), ["Vec::new", "Vec::new().len"]);
}

// Guard (tree-sitter.ts:509-528, 6005-6013): `!isReady()` parses as `(!isReady)()`; the prefix operator is peeled
// off the callee, so the call is `isReady`.
#[test]
fn guard_recovery_u2_a_swift_prefix_operator_is_peeled_off_the_callee() {
    assert_eq!(swift_calls("func f() { if !isReady() {} }"), ["isReady"]);
}

// Guard (tree-sitter.ts:509-528, 6103-6108): `!store.contains(x)` parses as `(!store).contains(x)`; the prefix
// operator is peeled off the receiver, so the call is `store.contains`.
#[test]
fn guard_recovery_u2_a_swift_prefix_operator_is_peeled_off_the_receiver() {
    assert_eq!(swift_calls("func f() { if !store.contains(x) {} }"), ["store.contains"]);
}

// Guard (tree-sitter.ts:601-615, 6193-6208): the inner call's text is read from the innermost wrapped operand, so
// `!Foo.make().isOn()` re-encodes the type chain `Foo.make().isOn` rather than leaving the bare method.
#[test]
fn guard_recovery_u2_a_swift_inner_call_is_read_past_a_prefix_on_its_left_edge() {
    assert_eq!(swift_calls("func f() { if !Foo.make().isOn() {} }"), ["Foo.make", "Foo.make().isOn"]);
}

// Guard (tree-sitter.ts:509-512, 6464-6466): an implicit member's leading `.` is part of its name, not a wrapper, so
// `.success(x)` calls `.success`.
#[test]
fn guard_recovery_u2_a_swift_implicit_member_keeps_its_leading_dot() {
    assert_eq!(swift_calls("func f() { let r: R = .success(x) }"), [".success"]);
}

// Guard (tree-sitter.ts:623-629, 6373-6383): an identifier-rooted optional chain keeps its path, the `?.` read as `.`.
#[test]
fn guard_recovery_u2_an_optional_identifier_chain_keeps_its_dotted_path() {
    assert_eq!(typescript_calls("function f() { a?.b?.c(); }"), ["a.b.c"]);
}

// Guard (tree-sitter.ts:623-629, 749-759, 6403-6414): a chain rooted at `this` is no identifier chain, and a `this`
// chain keeps the bare method name.
#[test]
fn guard_recovery_u2_a_deep_this_chain_keeps_the_bare_method() {
    assert_eq!(typescript_calls("function f() { this.a.b.c(); }"), ["c"]);
}

// Guard (tree-sitter.ts:623-629, 6403-6414): a chain rooted at a call or at parentheses is no identifier chain and no
// bare receiver, so it names nothing; only the inner call `f2` is recorded.
#[test]
fn guard_recovery_u2_call_and_parenthesis_rooted_chains_name_nothing() {
    assert_eq!(typescript_calls("function f() { f2().list.map(); (a).b.c(); }"), ["f2"]);
}

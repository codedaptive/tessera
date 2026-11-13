//! Receiver recovery from the call site (fork `name-matcher.ts:4325-4356`).

use super::bare_call_receiver::bare_call_receiver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

fn receiver(source: &str, name: &str, kind: EdgeKind) -> Option<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Sources/A/Test.swift", source);
    let mut r = uref("caller", name, kind.into(), "Sources/A/Test.swift", Language::Swift, 1);
    r.column = 4;
    bare_call_receiver(&r, &ctx)
}

#[test]
fn bare_call_has_no_receiver() {
    assert_eq!(receiver("    register()", "register", EdgeKind::Calls), None);
}

#[test]
fn lowercase_self_is_self() {
    assert_eq!(receiver("    self.m()", "m", EdgeKind::Calls).as_deref(), Some("self"));
}

#[test]
fn uppercase_self_is_self() {
    assert_eq!(receiver("    Self.m()", "m", EdgeKind::Calls).as_deref(), Some("self"));
}

#[test]
fn super_is_self() {
    assert_eq!(receiver("    super.m()", "m", EdgeKind::Calls).as_deref(), Some("self"));
}

#[test]
fn super_constructor_is_self() {
    assert_eq!(receiver("    super(x).m()", "m", EdgeKind::Calls).as_deref(), Some("self"));
}

#[test]
fn chained_receiver_is_returned() {
    assert_eq!(receiver("    BGTaskScheduler.shared.register()", "register", EdgeKind::Calls).as_deref(), Some("BGTaskScheduler.shared"));
}

#[test]
fn receiver_continued_on_next_line_is_found() {
    assert_eq!(receiver("    foo\n    .register(x)", "register", EdgeKind::Calls).as_deref(), Some("foo"));
}

#[test]
fn non_call_reference_has_no_receiver() {
    assert_eq!(receiver("    self.m()", "m", EdgeKind::References), None);
}

#[test]
fn optional_chain_is_a_receiver() {
    assert_eq!(receiver("    foo?.register()", "register", EdgeKind::Calls).as_deref(), Some("foo"));
}

#[test]
fn generic_angle_arguments_allow_a_call() {
    assert_eq!(receiver("    foo.register<Int>()", "register", EdgeKind::Calls).as_deref(), Some("foo"));
}

#[test]
fn generic_bracket_arguments_allow_a_closure_call() {
    assert_eq!(receiver("    foo.register[T] { x }", "register", EdgeKind::Calls).as_deref(), Some("foo"));
}

#[test]
fn a_name_inside_a_longer_identifier_is_not_a_call() {
    assert_eq!(receiver("    foo.preregister()", "register", EdgeKind::Calls), None);
}

#[test]
fn a_dollar_prefix_is_part_of_the_identifier() {
    assert_eq!(receiver("    foo.$register()", "register", EdgeKind::Calls), None);
}

#[test]
fn a_non_identifier_reference_is_not_examined() {
    assert_eq!(receiver("    foo.register()", "foo.register", EdgeKind::Calls), None);
}

#[test]
fn a_name_without_a_call_is_not_found() {
    assert_eq!(receiver("    foo.register", "register", EdgeKind::Calls), None);
}

#[test]
fn long_receiver_keeps_only_its_last_forty_characters() {
    assert_eq!(receiver("    abcdefghij0123456789012345678901234567890123456789.register()", "register", EdgeKind::Calls).as_deref(), Some("0123456789012345678901234567890123456789"));
}

#[test]
fn finds_a_call_seven_lines_after_the_reference() {
    assert_eq!(receiver("    foo\n\n\n\n\n\n\n.register()", "register", EdgeKind::Calls).as_deref(), Some("foo"));
}

#[test]
fn ignores_a_call_eight_lines_after_the_reference() {
    assert_eq!(receiver("    foo\n\n\n\n\n\n\n\n.register()", "register", EdgeKind::Calls), None);
}

use super::{go_short_decls, GoDecl, GoDeclKind};
use std::collections::HashMap;

fn decls(code: &str) -> HashMap<String, Vec<GoDecl>> {
    let mut decls = HashMap::new();
    go_short_decls(code, &mut decls);
    decls
}

#[test]
fn every_name_of_the_list_is_a_local() {
    // Fork name-matcher.ts:3451-3465.
    let found = decls("a, b := f()");
    assert_eq!(found["a"][0].at, 0);
    assert_eq!(found["b"][0].at, 3);
    for name in ["a", "b"] {
        assert_eq!(found[name][0].kind, GoDeclKind::Local);
        assert_eq!(found[name][0].type_, None);
    }
}

#[test]
fn a_lone_name_takes_a_literal_or_new_type() {
    // Fork name-matcher.ts:3472-3475.
    let found = decls("x := &pkg.T{}");
    assert_eq!(found["x"][0].type_.as_deref(), Some("pkg.T"));
    assert_eq!(found["x"][0].from.as_deref(), Some("pkg"));
    assert_eq!(decls("x := new(T)")["x"][0].type_.as_deref(), Some("T"));
    assert_eq!(decls("s := struct{}{}")["s"][0].type_, None);
    assert_eq!(decls("a, b := T{}, T{}")["a"][0].type_, None);
}

#[test]
fn the_lead_decides_header_and_case() {
    // Fork name-matcher.ts:3466-3468.
    assert_eq!(decls(" if err := f(); err != nil {")["err"][0].kind, GoDeclKind::Header);
    assert_eq!(decls("} else if v := g(); v {")["v"][0].kind, GoDeclKind::Header);
    assert_eq!(decls("\tfor i := 0; i < n; i++ {")["i"][0].kind, GoDeclKind::Header);
    assert_eq!(decls(" case v := <-ch:")["v"][0].kind, GoDeclKind::Case);
    assert_eq!(decls("} else x := 1")["x"][0].kind, GoDeclKind::Local);
}

#[test]
fn a_list_stops_at_a_selector_or_a_numeral() {
    // Fork name-matcher.ts:3458.
    let found = decls("x.y, c := f()");
    assert!(found.contains_key("c"));
    assert!(!found.contains_key("y"));
    assert!(decls("1x := 2").is_empty());
}

#[test]
fn the_blank_identifier_declares_nothing() {
    let found = decls("_ , y := f()");
    assert!(!found.contains_key("_"));
    assert_eq!(found["y"][0].at, 4);
}

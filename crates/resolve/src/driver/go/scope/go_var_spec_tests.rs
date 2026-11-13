use super::{go_var_spec, GoDecl};
use std::collections::HashMap;

fn spec(code: &str) -> HashMap<String, Vec<GoDecl>> {
    let mut decls = HashMap::new();
    go_var_spec(code, 0, &mut decls);
    decls
}

#[test]
fn names_before_a_type_take_it() {
    // Fork name-matcher.ts:3485-3501.
    assert_eq!(spec("x int\n")["x"][0].type_.as_deref(), Some("int"));
    let found = spec("  c *T;");
    assert_eq!(found["c"][0].at, 2);
    assert_eq!(found["c"][0].type_.as_deref(), Some("*T"));
    assert_eq!(spec("ch <-chan int")["ch"][0].type_.as_deref(), Some("<-chan int"));
}

#[test]
fn names_before_an_assignment_or_line_end_have_no_type() {
    let found = spec("a, b = 1, 2");
    assert_eq!(found["a"][0].at, 0);
    assert_eq!(found["b"][0].at, 3);
    assert_eq!(found["b"][0].type_, None);
    assert_eq!(spec("x\n")["x"][0].type_, None);
}

#[test]
fn anything_else_after_the_names_is_no_spec() {
    assert!(spec("x == y").is_empty());
    assert!(spec("x.y").is_empty());
    assert!(spec("1x int").is_empty());
}

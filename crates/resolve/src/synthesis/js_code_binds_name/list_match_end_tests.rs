use super::list_match_end::list_match_end;
use super::list_scan::ListScan;

/// 4fdda779 name-matcher.ts:13792-13796 with localBindingPatterns' `param` (:14062-14067): the match from one `(` ends
/// past the `{` or `=>` after the list, its return type read greedily; a control-flow head or a call matches nothing.
#[test]
fn zut_list_match_end_ends_where_the_regex_does() {
    let rows: [(&str, usize, Option<usize>); 6] = [
        ("function f(a, View) {", 10, Some(21)),
        ("if (View) {", 3, None),
        ("f(a, View);", 1, None),
        ("(View): { a } {", 0, Some(15)),
        ("(x = (a, b) => a, View) => 1", 0, Some(26)),
        ("(View, b) {", 0, Some(11)),
    ];
    for (text, open, expected) in rows {
        assert_eq!(list_match_end(text, open, "View", &mut ListScan::default()), expected, "{text:?} at {open}");
    }
}

/// One scan shared by every `(` of a text gives each `(` the end a fresh scan gives it, including where walks from
/// different `(` reach the same heads.
#[test]
fn zut_list_match_end_shared_scan_ends_as_a_fresh_one() {
    let calls = "function g() { a.call(this, b), c.apply(this, d), e(this); }\n".repeat(3);
    let typed_this = format!("{calls}function f(this: Foo, x) {{");
    let rows: [(&str, &str); 6] = [
        (&calls, "this"),
        (&typed_this, "this"),
        ("f(g(a, b), function (b, name) {", "name"),
        // The walks from `g(` and from `f(` both run past the bare `]` to the head `z`.
        ("g(w); function f(a, name) {} ], z", "name"),
        ("g(w); function f(a, z) {} ], z, name) {", "name"),
        ("h(a, [b], name); k(c, {d}, name) => 1", "name"),
    ];
    for (text, name) in rows {
        let mut shared = ListScan::default();
        for (open, _) in text.match_indices('(') {
            assert_eq!(
                list_match_end(text, open, name, &mut shared),
                list_match_end(text, open, name, &mut ListScan::default()),
                "{text:?} at {open}"
            );
        }
    }
}

/// Hand-read ends over a shared scan: the later `(` still finds its list after an earlier walk failed on shared heads.
#[test]
fn zut_list_match_end_shared_scan_hand_read() {
    let text = "g(w); function f(a, name) {} ], z";
    let mut shared = ListScan::default();
    let ends: Vec<Option<usize>> =
        text.match_indices('(').map(|(open, _)| list_match_end(text, open, "name", &mut shared)).collect();
    assert_eq!(ends, [None, Some(27)]);
}

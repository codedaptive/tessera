//! Python receiver patterns before type normalization.

use super::python_receiver_matcher::python_receiver_matcher;

// Fork name-matcher.ts:22787,22790: manager capture precedes the general constructor capture.
#[test]
fn zut_python_matcher_django_manager_pattern_order() {
    let read = python_receiver_matcher("g").unwrap();
    assert_eq!(read("g = Group.objects.create(name=x)"), vec!["Group", "Group.objects.create"]);
}

// Fork name-matcher.ts:22790 and :22740-22748: statements begin at line start or after a semicolon.
#[test]
fn zut_python_matcher_constructor_statement_boundaries() {
    let read = python_receiver_matcher("kit").unwrap();
    assert_eq!(read("        kit = QueueKit(tmp)"), vec!["QueueKit"]);
    assert_eq!(read("a = 1; kit = QueueKit(tmp)"), vec!["QueueKit"]);
    assert_eq!(read("f(kit=QueueKit(tmp))"), Vec::<String>::new());
}

// Fork name-matcher.ts:22790: a constructor-looking keyword argument ending in comma is refused.
#[test]
fn zut_python_matcher_refuses_trailing_comma() {
    let read = python_receiver_matcher("prefix").unwrap();
    assert_eq!(read("prefix=IPNetwork(x),"), Vec::<String>::new());
    assert_eq!(read("    f(prefix=IPNetwork(x),"), Vec::<String>::new());
}

// Fork name-matcher.ts:22790: equality and lowercase callees are not constructor assignments.
#[test]
fn zut_python_matcher_refuses_equality_and_lowercase_callee() {
    assert_eq!(python_receiver_matcher("x").unwrap()("x == Foo(1)"), Vec::<String>::new());
    assert_eq!(python_receiver_matcher("conn").unwrap()("conn = sqlite3.connect(p)"), Vec::<String>::new());
}

// Fork bug row 13, name-matcher.ts:22791,22796: its comment promises `pkg.Logger`, but the regex cannot read a lowercase prefix.
#[test]
fn zut_python_matcher_quoted_annotations() {
    let read = python_receiver_matcher("lg").unwrap();
    assert_eq!(read("lg: \"Logger\""), vec!["Logger"]);
    assert_eq!(read("lg: 'pkg.Logger'"), Vec::<String>::new());
    assert_eq!(read("lg: 'Pkg.Logger'"), vec!["Pkg.Logger"]);
}

// Correct answer kept for fork-bug row 13 (name-matcher.ts:22791-22796).
#[test]
#[ignore = "fork bug row 13: fork comment name-matcher.ts:22791-22795 promises the type, regex :22796 does not read it"]
fn zut_correct_python_matcher_quoted_lowercase_module_annotation() {
    let read = python_receiver_matcher("lg").unwrap();
    assert_eq!(read("lg: 'pkg.Logger'"), vec!["pkg.Logger".to_string()]);
}

// Fork name-matcher.ts:22797: the unquoted parameter annotation survives a trailing comma.
#[test]
fn zut_python_matcher_parameter_annotation_with_comma() {
    let read = python_receiver_matcher("status").unwrap();
    assert_eq!(read("    def reply(self, job_id: str, status: ObservationStatus,"), vec!["ObservationStatus"]);
}

// Fork name-matcher.ts:22796-22797: the receiver is literal, with ASCII word boundaries.
#[test]
fn zut_python_matcher_literal_receiver_and_ascii_boundaries() {
    let read = python_receiver_matcher("x.y").unwrap();
    assert_eq!(read("éx.y: Logger"), vec!["Logger"]);
    assert_eq!(read("xAy: Logger"), Vec::<String>::new());
    assert_eq!(read("prefixx.y: Logger"), Vec::<String>::new());
}

use super::python_bound_below;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};
use std::collections::HashMap;

/// Fork name-matcher.ts:4854,4858-4864: a parameter in a multiline signature is bound everywhere.
#[test]
fn zut_python_bound_below_multiline_parameter() {
    let lines = ["def f(", "    red: str,", "):", "    red()"].map(String::from);
    let f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 1);
    assert_eq!(python_bound_below("red", Some(&f), &lines, &[true, false, false, true], &HashMap::new()), Some(-1));
}

/// Fork name-matcher.ts:567-589,4867-4872: an assignment is recorded at its body line, not an argument continuation.
#[test]
fn zut_python_bound_below_statement_start_assignment() {
    let lines = ["def f():", "    f(", "        through=value)", "    through = value"].map(String::from);
    let f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 1);
    assert_eq!(python_bound_below("through", Some(&f), &lines, &[true, true, false, true], &HashMap::new()), Some(3));
    assert_eq!(python_bound_below("through", Some(&f), &lines[..3], &[true, true, false], &HashMap::new()), None);
}

/// Fork name-matcher.ts:4853,4870: loop and as targets bind even on continuation lines.
#[test]
fn zut_python_bound_below_for_and_as_targets() {
    let f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 1);
    for text in ["    for red in values:", "    with context() as red:", "    except Error as red:"] {
        let lines = ["def f():".to_string(), text.to_string()];
        assert_eq!(python_bound_below("red", Some(&f), &lines, &[true, false], &HashMap::new()), Some(1), "{text}");
    }
}

/// Fork name-matcher.ts:4843: a from-imported name is not a local binding even if assigned.
#[test]
fn zut_python_bound_below_import_wins_over_assignment() {
    let lines = ["red = 1".to_string()];
    assert_eq!(python_bound_below("red", None, &lines, &[true], &HashMap::from([("red".into(), "pkg".into())])), None);
}

/// Fork name-matcher.ts:4879-4883: a module tuple assignment overrides a later body binding.
#[test]
fn zut_python_bound_below_module_tuple_overrides_body() {
    let lines = ["red, green = (1, 2)", "def f():", "    red = 3"].map(String::from);
    let f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 2);
    assert_eq!(python_bound_below("red", Some(&f), &lines, &[true, true, true], &HashMap::new()), Some(-1));
}

//! Literal Python star exports.

use super::python_star_exports::python_star_exports;

#[test]
fn zut_python_all_missing_is_unknown() {
    assert_eq!(python_star_exports("def shown(): pass\n"), None);
}

#[test]
fn zut_python_all_literal_list_returns_names() {
    let expected = ["shown".to_string(), "other".to_string()]
        .into_iter()
        .collect();
    assert_eq!(
        python_star_exports("__all__ = [\"shown\", 'other']\n"),
        Some(expected)
    );
}

#[test]
fn zut_python_all_literal_tuple_returns_names() {
    let expected = ["a".to_string()].into_iter().collect();
    assert_eq!(python_star_exports("__all__ = (\"a\",)\n"), Some(expected));
}

#[test]
fn zut_python_all_literal_append_adds_names() {
    let expected = ["a".to_string(), "b".to_string()].into_iter().collect();
    assert_eq!(
        python_star_exports("__all__ = [\"a\"]\n__all__ += [\"b\"]\n"),
        Some(expected)
    );
}

#[test]
fn zut_python_all_annotated_literal_returns_names() {
    let expected = ["a".to_string()].into_iter().collect();
    assert_eq!(
        python_star_exports("__all__: list[str] = [\"a\"]\n"),
        Some(expected)
    );
}

#[test]
fn zut_python_all_nonliteral_expression_is_unknown() {
    assert_eq!(python_star_exports("__all__ = base + [\"a\"]\n"), None);
}

#[test]
fn zut_python_all_extend_is_unknown() {
    assert_eq!(
        python_star_exports("__all__ = [\"b\"]\n__all__.extend([\"a\"])\n"),
        None
    );
}

#[test]
fn zut_python_all_empty_means_public_names() {
    assert_eq!(python_star_exports("__all__ = []\n"), None);
}

#[test]
fn zut_python_all_inside_docstring_is_ignored() {
    assert_eq!(
        python_star_exports("\"\"\"\n__all__ = [\"x\"]\n\"\"\"\n"),
        None
    );
}

#[test]
fn zut_python_all_trailing_expression_is_unknown() {
    assert_eq!(python_star_exports("__all__ = [\"a\"] + extra\n"), None);
}

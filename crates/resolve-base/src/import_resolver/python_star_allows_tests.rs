//! `python_star_allows`: the names `from <file> import *` binds.

use super::python_star_allows::python_star_allows;
use super::test_fixture::project;

#[test]
fn zut_python_star_allows_only_a_literal_all() {
    let ctx = project(
        &[("pkg/more.py", "__all__ = ['_kept']\ndef shown(): pass\n")],
        vec![],
    );
    assert!(python_star_allows("pkg/more.py", "_kept", &ctx));
    assert!(!python_star_allows("pkg/more.py", "shown", &ctx));
}

#[test]
fn zut_python_star_allows_public_names_without_all() {
    let ctx = project(
        &[("pkg/more.py", "def shown(): pass\ndef _hidden(): pass\n")],
        vec![],
    );
    assert!(python_star_allows("pkg/more.py", "shown", &ctx));
    assert!(!python_star_allows("pkg/more.py", "_hidden", &ctx));
}

#[test]
fn zut_python_star_allows_public_names_of_an_unreadable_file() {
    let ctx = project(&[], vec![]);
    assert!(python_star_allows("pkg/gone.py", "shown", &ctx));
    assert!(!python_star_allows("pkg/gone.py", "_hidden", &ctx));
}

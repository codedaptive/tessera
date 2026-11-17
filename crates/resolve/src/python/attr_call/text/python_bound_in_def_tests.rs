use super::python_bound_in_def;

mod integration {
    use super::*;
    // Fork name-matcher.ts:28214-28234.
    #[test]
    fn zit_bound_in_def_parameters_and_statement_targets() {
        for statement in ["    name = 1", "    for name in items:", "    with thing as name:", "    if (name := value):", "    def name():"] {
            let lines = ["def f(arg):", statement, "    use()"].map(String::from);
            assert!(python_bound_in_def(&lines, 1, 3, "name", true), "{statement}");
        }
        let lines = ["def f(name):", "    pass"].map(String::from);
        assert!(python_bound_in_def(&lines, 1, 3, "name", true));
        assert!(!python_bound_in_def(&lines, 1, 3, "name", false));
    }

    #[test]
    fn zit_bound_in_def_ignores_imports_and_nested_body() {
        let lines = ["def f():", "    import pkg as name", "    def inner():", "        name = 1", "    use()"].map(String::from);
        assert!(!python_bound_in_def(&lines, 1, 5, "name", true));
    }
}

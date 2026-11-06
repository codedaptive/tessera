use super::{
    binding_names,
    test_support::{find, with_tree},
};
#[test]
fn declarators_and_local_patterns_contribute_only_the_bound_identifiers() {
    let ts = "const TOKEN = 1;";
    with_tree("typescript", ts, |root| {
        assert_eq!(
            binding_names(find(root, "variable_declarator"), ts),
            ["TOKEN"]
        )
    });
    let rust = "fn f() { let TOKEN = 2; }";
    with_tree("rust", rust, |root| {
        assert_eq!(
            binding_names(find(root, "let_declaration"), rust),
            ["TOKEN"]
        )
    });
    let c = "int *TOKEN = 0;";
    with_tree("c", c, |root| {
        assert_eq!(binding_names(find(root, "init_declarator"), c), ["TOKEN"])
    });
}

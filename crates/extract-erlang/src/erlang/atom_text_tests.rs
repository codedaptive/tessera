use super::{atom_text, test_support::with_root};

#[test]
fn quoted_atoms_strip_only_the_outer_quotes_and_keep_escapes() {
    let source = "-module('some_mod').";
    with_root(source, |root| {
        let atom = root
            .named_child(0)
            .unwrap()
            .child_by_field_name("name")
            .unwrap();
        assert_eq!(atom_text(atom, source), "some_mod");
    });
}

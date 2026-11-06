use super::blank_c_statement_macro_calls;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_c_statement_macro_calls(&s.encode_utf16().collect::<Vec<u16>>()))
}

fn blank(s: &str) -> String {
    s.chars().map(|c| if c == '\n' || c == '\r' { c } else { ' ' }).collect()
}

#[test]
fn blanks_an_iterator_macro_before_its_block() {
    let head = "list_for_each_entry(pos, head, member)";
    assert_eq!(run(&format!("  {head} {{\n    x();\n  }}\n")), format!("  {} {{\n    x();\n  }}\n", blank(head)));
    assert_eq!(run("\tPG_FOREACH(reg)\n\t{\n"), "\t               \n\t{\n");
    // Wrapped arguments.
    let src = "\thlist_for_each_entry_rcu(p, head, hlist,\n\t\tlockdep_is_held(&m)) {\n";
    assert_eq!(run(src), format!("\t{}\n{} {{\n", blank("hlist_for_each_entry_rcu(p, head, hlist,"), blank("\t\tlockdep_is_held(&m))")));
}

#[test]
fn leaves_calls_keywords_constructors_and_file_scope() {
    for src in ["  foo(x);\n", "  if (x) {\n", "  Widget(int a) {\n", "foo(x) {\n", "  foo(x)\n  + 1;\n", "  foo(a,\n  b);\n"] {
        assert_eq!(run(src), src);
    }
}

#[test]
fn a_raw_string_argument_neither_unbalances_nor_hides_the_call() {
    // The fork's raw-string test.
    let annotation = "for_each_item(R\"TAG(\" ) unbalanced ( \" \\\nUE_DEPRECATED(\n)TAG\")";
    let head = "void iterate() {\n  ";
    let tail = " {\n    visit();\n  }\n}\n";
    assert_eq!(run(&format!("{head}{annotation}{tail}")), format!("{head}{}{tail}", blank(annotation)));
}

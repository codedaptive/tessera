use super::python_function_module_alias;
use crate::context::MemoryContext;
use crate::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

fn alias(content: &str) -> Option<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.py", content);
    let mut f = node("run", NodeKind::Function, "run", "run", "main.py", Language::Python, 1);
    f.end_line = content.lines().count() as u32;
    ctx.add_node(f);
    let r = uref("run", "lg.append", EdgeKind::Calls.into(), "main.py", Language::Python, content.lines().count() as u32);
    python_function_module_alias("lg", &r, &ctx)
}

#[test]
fn zut_gap3_dotted_function_import_alias_returns_module() {
    assert_eq!(alias("def run():\n    import pkg.ledger as lg\n    lg.append(1)\n"), Some("pkg.ledger".into()));
}

#[test]
fn zut_gap3_undotted_function_import_is_not_alias() {
    assert_eq!(alias("def run():\n    import ledger as lg\n    lg.append(1)\n"), None);
}

#[test]
fn zut_gap3_assignment_in_same_function_disqualifies_alias() {
    assert_eq!(alias("def run():\n    import pkg.ledger as lg\n    lg = other\n    lg.append(1)\n"), None);
}

#[test]
fn zut_gap3_multiple_imported_modules_disqualify_alias() {
    assert_eq!(alias("def run():\n    import pkg.ledger as lg\n    import other.ledger as lg\n    lg.append(1)\n"), None);
}

use super::python_imports_in_scope;
use crate::context::MemoryContext;
use crate::test_support::{node, uref};
use crate::types::ImportMapping;
use ::shared::{EdgeKind, Language, NodeKind};

fn mapping(local: &str, source: &str, exported: &str, namespace: bool) -> ImportMapping {
    ImportMapping {
        local_name: local.into(), exported_name: exported.into(), source: source.into(),
        is_default: false, is_namespace: namespace, resolved_path: None,
    }
}

fn scope(content: &str, imports: &[ImportMapping]) -> Vec<ImportMapping> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.py", content);
    let mut f = node("run", NodeKind::Function, "run", "run", "main.py", Language::Python, 1);
    f.end_line = content.lines().count() as u32;
    ctx.add_node(f);
    let r = uref("run", "ledger.append", EdgeKind::Calls.into(), "main.py", Language::Python, content.lines().count() as u32);
    python_imports_in_scope(&r, imports, &ctx)
}

#[test]
fn zut_gap3_local_parameter_removes_only_receiver_mappings() {
    let imports = vec![mapping("ledger", "pkg", "ledger", false), mapping("other", "pkg", "other", false)];
    assert_eq!(scope("def run(ledger):\n    ledger.append(1)\n", &imports), vec![imports[1].clone()]);
}

#[test]
fn zut_gap3_shadowed_dotted_namespace_head_loses_mapping() {
    let imports = vec![mapping("sub", "pkg.sub", "*", true)];
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.py", "def run(pkg):\n    pkg.append(1)\n");
    let mut f = node("run", NodeKind::Function, "run", "run", "main.py", Language::Python, 1);
    f.end_line = 2;
    ctx.add_node(f);
    let r = uref("run", "pkg.append", EdgeKind::Calls.into(), "main.py", Language::Python, 2);
    assert!(python_imports_in_scope(&r, &imports, &ctx).is_empty());
}

#[test]
fn zut_gap3_global_preserves_module_mapping() {
    let imports = vec![mapping("ledger", "pkg", "ledger", false)];
    assert_eq!(scope("def run():\n    global ledger\n    ledger.append(1)\n", &imports), imports);
}

#[test]
fn zut_gap3_function_import_keeps_only_matching_binding() {
    let imports = vec![mapping("ledger", "pkg", "ledger", false), mapping("ledger", "other", "ledger", false)];
    assert_eq!(scope("def run():\n    from other import ledger\n    ledger.append(1)\n", &imports), vec![imports[1].clone()]);
}

//! Each grammar's switch/match case names its actual selector and written arm, without simulating fallthrough.
use tree_sitter::Node;
use super::{BranchGuard, branch_condition_text};
pub(crate) fn branch_case_guard(parent: Node<'_>, child: Node<'_>, source: &str, language: &str) -> Option<BranchGuard> {
    match parent.kind() {
        "switch_case" | "switch_default" => js(parent, child, source),
        "case_statement" => c(parent, child, source),
        "expression_case" | "type_case" | "communication_case" | "default_case" => go(parent, child, source),
        "switch_entry" => swift(parent, child, source),
        "when_entry" => kotlin(parent, child, source),
        "case_clause" if language == "python" => python(parent, child, source),
        "switch_block_statement_group" | "switch_rule" => java(parent, child, source),
        "switch_section" => csharp_section(parent, child, source),
        "switch_expression_arm" => csharp_arm(parent, child, source),
        _ => None,
    }
}
fn label(subject: Option<Node<'_>>, value: String, default: bool, strict: bool, otherwise: &str, source: &str) -> Option<BranchGuard> {
    let subject = branch_condition_text(subject, source);
    let text = match (default, subject.is_empty()) {
        (true, true) => otherwise.into(), (true, false) => format!("{subject}: {otherwise}"),
        (false, true) => value, (false, false) => format!("{subject} {} {value}", if strict { "===" } else { "==" }),
    };
    (!text.is_empty()).then_some(BranchGuard { text, negated: false })
}
fn grand(node: Node<'_>) -> Option<Node<'_>> { node.parent()?.parent() }
fn js(parent: Node<'_>, child: Node<'_>, source: &str) -> Option<BranchGuard> {
    let value = parent.child_by_field_name("value");
    if value.is_some_and(|n| n.id() == child.id()) { return None; }
    label(grand(parent).and_then(|n| n.child_by_field_name("value")), branch_condition_text(value, source), parent.kind() == "switch_default", true, "default", source)
}
fn c(parent: Node<'_>, child: Node<'_>, source: &str) -> Option<BranchGuard> {
    let value = parent.child_by_field_name("value");
    if value.is_some_and(|n| n.id() == child.id()) { return None; }
    label(grand(parent).and_then(|n| n.child_by_field_name("condition")), branch_condition_text(value, source), value.is_none(), false, "default", source)
}
fn go(parent: Node<'_>, child: Node<'_>, source: &str) -> Option<BranchGuard> {
    let value = parent.child_by_field_name("value").or_else(|| parent.child_by_field_name("type")).or_else(|| parent.child_by_field_name("communication"));
    if value.is_some_and(|n| n.id() == child.id()) { return None; }
    let subject = if parent.kind() == "communication_case" { None } else { parent.parent().and_then(|n| n.child_by_field_name("value")) };
    label(subject, branch_condition_text(value, source), parent.kind() == "default_case", false, "default", source)
}
fn swift(parent: Node<'_>, child: Node<'_>, source: &str) -> Option<BranchGuard> {
    let mut cursor = parent.walk(); let pattern = parent.named_children(&mut cursor).find(|n| n.kind() == "switch_pattern");
    if pattern.is_some_and(|n| n.id() == child.id()) { return None; }
    let mut walk = parent.walk(); let default = parent.children(&mut walk).any(|n| n.kind() == "default_keyword");
    label(parent.parent().and_then(|n| n.child_by_field_name("expr")), branch_condition_text(pattern, source), default, false, "default", source)
}
fn kotlin(parent: Node<'_>, child: Node<'_>, source: &str) -> Option<BranchGuard> {
    if child.kind() != "control_structure_body" { return None; }
    let when = parent.parent()?; let mut walk = when.walk(); let subject = when.named_children(&mut walk).find(|n| n.kind() == "when_subject");
    let subject_text = branch_condition_text(subject, source); let stripped = subject_text.strip_prefix('(').and_then(|s| s.strip_suffix(')')).unwrap_or(&subject_text);
    let mut cursor = parent.walk(); let conds = parent.named_children(&mut cursor).filter(|n| n.kind() == "when_condition").map(|n| branch_condition_text(Some(n), source)).collect::<Vec<_>>();
    let text = match (conds.is_empty(), stripped.is_empty()) { (true, true) => "else".into(), (true, false) => format!("{stripped}: else"), (false, true) => conds.join(", "), (false, false) => format!("{stripped} == {}", conds.join(", ")) };
    Some(BranchGuard { text, negated: false })
}
fn python(parent: Node<'_>, child: Node<'_>, source: &str) -> Option<BranchGuard> {
    if !parent.child_by_field_name("consequence").is_some_and(|n| n.id() == child.id()) { return None; }
    let mut cursor = parent.walk(); let value = branch_condition_text(parent.named_children(&mut cursor).find(|n| n.kind() == "case_pattern"), source);
    let default = value == "_" || value.is_empty();
    label(grand(parent).and_then(|n| n.child_by_field_name("subject")), value, default, false, "default", source)
}
fn java(parent: Node<'_>, child: Node<'_>, source: &str) -> Option<BranchGuard> {
    if child.kind() == "switch_label" { return None; }
    let mut cursor = parent.walk();
    let labels = parent.named_children(&mut cursor).filter(|n| n.kind() == "switch_label").map(|n| { let mut walk = n.walk(); n.named_children(&mut walk).map(|v| branch_condition_text(Some(v), source)).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ") }).filter(|s| !s.is_empty()).collect::<Vec<_>>();
    label(grand(parent).and_then(|n| n.child_by_field_name("condition")), labels.join(", "), labels.is_empty(), false, "default", source)
}
fn csharp_section(parent: Node<'_>, child: Node<'_>, source: &str) -> Option<BranchGuard> {
    let is_label = |n: Node<'_>| n.kind().ends_with("pattern") || n.kind().ends_with("switch_label");
    if is_label(child) { return None; }
    let mut cursor = parent.walk(); let value = parent.named_children(&mut cursor).filter(|n| is_label(*n)).map(|n| branch_condition_text(Some(n), source)).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", "); let default = value.is_empty();
    label(grand(parent).and_then(|n| n.child_by_field_name("value")), value, default, false, "default", source)
}
fn csharp_arm(parent: Node<'_>, child: Node<'_>, source: &str) -> Option<BranchGuard> {
    if !parent.child_by_field_name("expression").is_some_and(|n| n.id() == child.id()) { return None; }
    let value = branch_condition_text(parent.child_by_field_name("pattern"), source); let default = value == "_" || value.is_empty();
    label(parent.parent().and_then(|n| n.child_by_field_name("value")), value, default, false, "default", source)
}

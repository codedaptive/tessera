//! `exported_member`: a member of something a JS-family file exports, by the name a want reads.

use super::export_want::ExportWant;
use super::exported_member::exported_member;
use super::test_fixture::{decl, member, project};
use ::shared::NodeKind;

fn want(
    is_default: bool,
    is_namespace: bool,
    exported_name: &str,
    member_name: Option<&str>,
) -> ExportWant {
    ExportWant {
        is_default,
        is_namespace,
        exported_name: exported_name.into(),
        member_name: member_name.map(Into::into),
    }
}

#[test]
fn zut_exported_member_answers_a_member_by_the_wanted_name() {
    let ctx = project(
        &[
            (
                "m.ts",
                "export const d = { f() {} };\nexport const { f } = d;\nexport function g() {}\n",
            ),
            ("m.py", ""),
        ],
        vec![
            decl(NodeKind::Constant, "d", "m.ts", 1, true),
            member(NodeKind::Function, "d", "f", "m.ts", 1, true),
            decl(NodeKind::Function, "g", "m.ts", 3, true),
            member(NodeKind::Function, "C", "h", "m.py", 1, true),
        ],
    );
    let rows: [(&str, &str, ExportWant, Option<&str>); 5] = [
        (
            "named want",
            "m.ts",
            want(false, false, "f", None),
            Some("d::f@m.ts:1"),
        ),
        (
            "namespace want reads member_name",
            "m.ts",
            want(false, true, "m", Some("f")),
            Some("d::f@m.ts:1"),
        ),
        ("default want", "m.ts", want(true, false, "f", None), None),
        ("python file", "m.py", want(false, false, "h", None), None),
        (
            "own binding is no member",
            "m.ts",
            want(false, false, "g", None),
            None,
        ),
    ];
    for (case, file, w, expected) in rows {
        let actual = exported_member(file, &w, &ctx).map(|n| n.id);
        assert_eq!(actual.as_deref(), expected, "{case}");
    }
}

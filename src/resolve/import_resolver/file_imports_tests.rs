//! `file_imports` and `file_re_exports`: read once per file, a barrel in its own language.

use super::js_import_resolver::JsImportResolver;
use super::test_fixture::project;
use crate::resolve::types::ReExport;
use crate::shared::Language;

#[test]
fn imports_are_read_from_the_file_and_an_unreadable_file_has_none() {
    let ctx = project(&[("a.ts", "import { f } from './b';\n")], vec![]);
    let resolver = JsImportResolver::new();
    let found = resolver.file_imports(&ctx, "a.ts", Language::Typescript);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].local_name, "f");
    assert!(resolver
        .file_imports(&ctx, "missing.ts", Language::Typescript)
        .is_empty());
}

#[test]
fn the_second_read_is_the_first_one() {
    let ctx = project(&[("a.ts", "import { f } from './b';\n")], vec![]);
    let resolver = JsImportResolver::new();
    let first = resolver.file_imports(&ctx, "a.ts", Language::Typescript);
    let again = resolver.file_imports(&ctx, "a.ts", Language::Typescript);
    assert!(std::rc::Rc::ptr_eq(&first, &again));
}

#[test]
fn a_ts_barrel_is_read_as_typescript_whatever_the_importers_language() {
    let src = "export { a } from './a';\n";
    let ctx = project(
        &[
            ("lib/index.ts", src),
            ("lib/Index.TS", src),
            ("lib/index.ets", src),
        ],
        vec![],
    );
    let resolver = JsImportResolver::new();
    for file in ["lib/index.ts", "lib/Index.TS", "lib/index.ets"] {
        let found = resolver.file_re_exports(&ctx, file, Language::Svelte);
        assert!(
            matches!(found.first(), Some(ReExport::Named { .. })),
            "{file}"
        );
    }
}

#[test]
fn a_barrel_that_is_not_script_is_read_in_the_importers_language() {
    let ctx = project(&[("lib/x.svelte", "export { a } from './a';\n")], vec![]);
    assert!(JsImportResolver::new()
        .file_re_exports(&ctx, "lib/x.svelte", Language::Svelte)
        .is_empty());
}

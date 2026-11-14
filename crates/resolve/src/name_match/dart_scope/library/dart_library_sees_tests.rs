//! Fork `dart-libraries.ts:747-754`: `dartLibrarySees`.

use super::dart_library_sees::dart_library_sees;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;

fn sees(files: &[(&str, &str)], decl: &str, name: &str) -> bool {
    let mut ctx = MemoryContext::default();
    for (path, text) in files {
        ctx.add_file(path, text);
    }
    dart_library_sees("lib/main.dart", decl, name, &ctx, &ExactNameMemo::default())
}

#[test]
fn dart_an_import_brings_in_public_names_only() {
    let files = [("pubspec.yaml", "name: app\n"), ("lib/main.dart", "import 'tool.dart';\n"), ("lib/tool.dart", "")];
    assert!(sees(&files, "lib/tool.dart", "run"));
    assert!(!sees(&files, "lib/tool.dart", "_run"));
    assert!(!sees(&files, "lib/other.dart", "run"));
}

#[test]
fn dart_an_unknown_library_sees_everything() {
    assert!(sees(&[("lib/main.dart", "")], "lib/other.dart", "run"));
}

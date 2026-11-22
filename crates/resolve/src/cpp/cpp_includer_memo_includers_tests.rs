//! `CppIncluderMemo::includers`.

use std::collections::HashSet;

use super::cpp_includer_memo::CppIncluderMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

fn check_case(
    files: &[(&str, Language)],
    includes: &[(&str, &str, Language)],
    queries: &[(&str, &[&str])],
) {
    let mut ctx = MemoryContext::default();
    for &(path, language) in files {
        ctx.add_file(path, "");
        let name = path.rsplit('/').next().unwrap();
        ctx.add_node(node(&format!("file:{path}"), NodeKind::File, name, name, path, language, 1));
    }
    for (index, &(path, spec, language)) in includes.iter().enumerate() {
        ctx.add_node(node(&format!("import:{index}"), NodeKind::Import, spec, spec, path, language, 1));
    }
    let memo = CppIncluderMemo::default();
    let imports = JsImportResolver::new();
    for &(file, expected) in queries {
        let expected: HashSet<String> = expected.iter().map(|s| (*s).to_owned()).collect();
        assert_eq!(*memo.includers(file, &ctx, &imports), expected, "{file}");
    }
}

macro_rules! cases {
    ($($name:ident: $files:expr, $includes:expr, $queries:expr;)+) => {
        $(#[test]
        fn $name() {
            check_case($files, $includes, $queries);
        })+
    };
}

cases! {
    direct:
        &[("a.c", Language::C), ("x.h", Language::C)],
        &[("a.c", "x.h", Language::C)],
        &[("x.h", &["a.c"])];
    transitive:
        &[("b.c", Language::C), ("y.h", Language::C), ("x.h", Language::C)],
        &[("b.c", "y.h", Language::C), ("y.h", "x.h", Language::C)],
        &[("x.h", &["y.h", "b.c"])];
    sibling_wins:
        &[("app/main.c", Language::C), ("app/x.h", Language::C), ("lib/x.h", Language::C)],
        &[("app/main.c", "x.h", Language::C)],
        &[("lib/x.h", &[]), ("app/x.h", &["app/main.c"])];
    cycle_excludes_self:
        &[("x.h", Language::Cpp), ("y.h", Language::Cpp)],
        &[("x.h", "y.h", Language::Cpp), ("y.h", "x.h", Language::Cpp)],
        &[("x.h", &["y.h"])];
    typescript_import_ignored:
        &[("a.ts", Language::Typescript), ("x.h", Language::C)],
        &[("a.ts", "x.h", Language::Typescript)],
        &[("x.h", &[])];
    no_includers:
        &[("x.h", Language::C)],
        &[],
        &[("x.h", &[])];
}

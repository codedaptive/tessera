use super::js_code_binds_name;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

fn binds(source: &str, line: u32) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/app.tsx", source);
    let function = node("f", NodeKind::Function, "f", "f", "src/app.tsx", Language::Tsx, 1);
    js_code_binds_name("Card", &function, "src/app.tsx", line, &ctx)
}

#[test]
fn const_declaration_binds_name() {
    // 4fdda779 name-matcher.ts:13730-13737
    assert!(binds("function f() {\nconst Card = make();\n}", 2));
}

#[test]
fn let_declaration_binds_name() {
    // 4fdda779 name-matcher.ts:13730-13737
    assert!(binds("function f() {\nlet Card = make();\n}", 2));
}

#[test]
fn var_declaration_binds_name() {
    // 4fdda779 name-matcher.ts:13730-13737
    assert!(binds("function f() {\nvar Card = make();\n}", 2));
}

#[test]
fn arrow_parameter_binds_name() {
    // 4fdda779 name-matcher.ts:13792-13796,14062-14067
    assert!(binds("const f = (Card) => <Card />;", 1));
}

#[test]
fn later_function_parameter_binds_name() {
    // 4fdda779 name-matcher.ts:13792-13796,14062-14067
    assert!(binds("function f(a, Card) {\nreturn Card;\n}", 2));
}

#[test]
fn if_head_does_not_bind_name() {
    // 4fdda779 name-matcher.ts:13777-13795
    assert!(!binds("function f() {\nif (Card) { return 1; }\n}", 2));
}

#[test]
fn destructured_name_is_not_a_plain_declaration() {
    // 4fdda779 name-matcher.ts:13732-13737
    assert!(!binds("function f() {\nconst { Card } = x;\n}", 2));
}

#[test]
fn declaration_after_reference_line_does_not_bind() {
    // 4fdda779 name-matcher.ts:13965-13974
    assert!(!binds("function f() {\nuse(Card);\nconst Card = make();\n}", 2));
}

mod integration {
    use std::sync::Arc;

    use super::js_code_binds_name;
    use ::resolve_base::context::{MemoryContext, ResolutionContext};
    use ::resolve_base::test_support::node;
    use ::shared::{Language, Node, NodeKind};

    /// A `MemoryContext` whose `read_lines` hands out one stored allocation, as `StoreContext`'s memo does, so a
    /// repeated question can reach a remembered answer. Everything else is the `MemoryContext`'s.
    struct SharedLines {
        memory: MemoryContext,
        lines: Option<Arc<[String]>>,
    }

    impl SharedLines {
        fn new(source: &str) -> Self {
            let mut memory = MemoryContext::default();
            memory.add_file("src/app.tsx", source);
            let lines = memory.read_lines("src/app.tsx");
            SharedLines { memory, lines }
        }
    }

    impl ResolutionContext for SharedLines {
        fn get_nodes_in_file(&self, path: &str) -> Vec<Node> {
            self.memory.get_nodes_in_file(path)
        }
        fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
            self.memory.get_nodes_by_name(name)
        }
        fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> {
            self.memory.get_nodes_by_qualified_name(name)
        }
        fn get_node_by_id(&self, id: &str) -> Option<Node> {
            self.memory.get_node_by_id(id)
        }
        fn get_all_files(&self) -> Vec<String> {
            self.memory.get_all_files()
        }
        fn is_indexed_file(&self, path: &str) -> bool {
            self.memory.is_indexed_file(path)
        }
        fn read_file(&self, path: &str) -> Option<String> {
            self.memory.read_file(path)
        }
        fn read_lines(&self, path: &str) -> Option<Arc<[String]>> {
            (path == "src/app.tsx").then(|| self.lines.clone()).flatten()
        }
        fn file_exists(&self, path: &str) -> bool {
            self.memory.file_exists(path)
        }
        fn is_directory(&self, path: &str) -> bool {
            self.memory.is_directory(path)
        }
        fn list_directories(&self, path: &str) -> Vec<String> {
            self.memory.list_directories(path)
        }
        fn get_supertype_nodes(&self, id: &str) -> Vec<Node> {
            self.memory.get_supertype_nodes(id)
        }
        fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> {
            self.memory.get_unresolved_supertype_names(id)
        }
    }

    #[test]
    fn zit_remembered_answer_is_used_only_for_the_same_lines() {
        let declared = SharedLines::new("function f() {\nconst Card = make();\nuse(Card);\n}");
        let changed = SharedLines::new("function f() {\nconst Other = make();\nuse(Card);\n}");
        let mut function = node("f", NodeKind::Function, "f", "f", "src/app.tsx", Language::Tsx, 1);
        function.end_line = 4;
        // (context, expected): a cold call, a repeat that the memo answers, then the file changed under the same path,
        // function, line and name.
        let rows: [(&SharedLines, bool); 3] = [(&declared, true), (&declared, true), (&changed, false)];
        for (row, (ctx, expected)) in rows.into_iter().enumerate() {
            assert_eq!(js_code_binds_name("Card", &function, "src/app.tsx", 3, ctx), expected, "row {row}");
        }
    }
}

//! Test-only context construction for isolated node, scope and hook behaviour.

use super::{test_support::Config, ExtractorContext, LanguageExtractor, PositionLayer};
use crate::ExtractCancel;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;

pub fn with_context<T>(
    source: &str,
    config: &Config,
    f: impl FnOnce(&mut ExtractorContext, Node) -> T,
) -> T {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&config.grammar()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let cancel = ExtractCancel::new();
    let mut ctx = ExtractorContext {
        file_path: "src/test.rs",
        source,
        source_as_written: source,
        layer: PositionLayer::identity(),
        extractor: config,
        updated_at: 0,
        result: ExtractionResult::default(),
        node_stack: Vec::new(),
        ids: Default::default(),
        line_starts: ::kernel::textutil::line_starts(source),
        dependencies: Default::default(),
        hook_frames: Vec::new(),
        namespace_prefix: Vec::new(),
        object_path_owners: Default::default(),
        rust_type_ids: Default::default(),
        re_exports_as_written: None,
        re_export_imports: 0,
        walk_declared_types: false,
        cpp_brace: None,
        pascal: Default::default(),
        owns_objects: Default::default(),
        cancel: &cancel,
    };
    let file = crate::markup::markup_node(
        "file:src/test.rs".into(),
        NodeKind::File,
        "test.rs",
        "src/test.rs".into(),
        "src/test.rs",
        Language::Rust,
        0,
    );
    ctx.push_scope(file.id.clone());
    ctx.result.nodes.push(file);
    f(&mut ctx, tree.root_node())
}

#[test]
fn context_walk_source_reads_utf8_node_text() {
    with_context("fn café() {}", &Config::default(), |ctx, root| {
        let name = root.named_child(0).unwrap().child_by_field_name("name").unwrap();
        assert_eq!(ctx.walk_source().node_text(name), "café");
    });
}

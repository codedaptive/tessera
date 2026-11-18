//! A Pascal extraction whose `begin_file` hook hands the context and the tree's root to a test, before the walk, so
//! a test can call one Pascal method on a node of a real parse and read the state it leaves.

use super::super::{extract_tree_sitter, ExtractorContext, LanguageExtractor, LanguageHooks, MetadataHooks, WalkerOptions};
use ::shared::{ExtractionResult, Language};
use ::tree_sitter::Node;
use std::borrow::Cow;
use std::cell::RefCell;
use crate::tree_sitter::WalkSource;

type Run<'f> = Box<dyn FnOnce(&mut ExtractorContext, Node) + 'f>;

struct Probe<'f> {
    run: RefCell<Option<Run<'f>>>,
    signature_as_written: bool,
}

impl LanguageExtractor for Probe<'_> {
    fn grammar(&self) -> ::tree_sitter::Language {
        tree_sitter_pascal::LANGUAGE.into()
    }
    fn language(&self) -> Language {
        Language::Pascal
    }
    fn options(&self) -> WalkerOptions {
        WalkerOptions { signature_as_written: self.signature_as_written, ..WalkerOptions::default() }
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}

impl LanguageHooks for Probe<'_> {
    /// `Old` becomes `New` (same length, so offsets hold): a signature shows which source it was read from.
    fn pre_parse<'a>(&self, source: &'a str, _path: &str) -> Cow<'a, str> {
        Cow::Owned(source.replace("Old", "New"))
    }
    fn begin_file(&self, root: Node, ctx: &mut ExtractorContext) {
        if let Some(run) = self.run.borrow_mut().take() {
            run(ctx, root);
        }
    }
}

impl MetadataHooks for Probe<'_> {
    fn signature(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        Some(source[node.byte_range()].to_string())
    }
}

/// Runs `f` on the context of a clean Pascal parse of `source` at `path`, with the file node pushed.
pub(super) fn with_pascal_at<T>(
    path: &str,
    source: &str,
    signature_as_written: bool,
    f: impl FnOnce(&mut ExtractorContext, Node) -> T,
) -> T {
    probe_at(path, source, signature_as_written, false, f)
}

/// `with_pascal` for a fixture whose tree must have errors.
pub(super) fn with_broken_pascal<T>(source: &str, f: impl FnOnce(&mut ExtractorContext, Node) -> T) -> T {
    probe_at("Test.pas", source, false, true, f)
}

fn probe_at<T>(
    path: &str,
    source: &str,
    signature_as_written: bool,
    broken: bool,
    f: impl FnOnce(&mut ExtractorContext, Node) -> T,
) -> T {
    let mut out = None;
    let probe = Probe {
        run: RefCell::new(Some(Box::new(|ctx: &mut ExtractorContext, root: Node| {
            assert_eq!(root.has_error(), broken, "fixture's tree has errors: {broken}? {}", root.to_sexp());
            out = Some(f(ctx, root));
        }))),
        signature_as_written,
    };
    extract_tree_sitter(path, source, &probe);
    drop(probe);
    out.expect("begin_file ran the probe")
}

/// `with_pascal_at` for `Test.pas`, signatures read from the parsed source.
pub(super) fn with_pascal<T>(source: &str, f: impl FnOnce(&mut ExtractorContext, Node) -> T) -> T {
    with_pascal_at("Test.pas", source, false, f)
}

/// The whole extraction of `source` at `Test.pas` through the probe, whose signature hook reads the header's text.
pub(super) fn extract_signed(source: &str, signature_as_written: bool) -> ExtractionResult {
    let probe = Probe { run: RefCell::new(None), signature_as_written };
    extract_tree_sitter("Test.pas", source, &probe)
}

/// The `nth` (from 0) node of `kind` under `root`, depth first in source order.
pub(super) fn find<'t>(root: Node<'t>, kind: &str, nth: usize) -> Node<'t> {
    let mut found = Vec::new();
    collect(root, kind, &mut found);
    *found.get(nth).unwrap_or_else(|| panic!("no {kind} #{nth} in {}", root.to_sexp()))
}

fn collect<'t>(node: Node<'t>, kind: &str, found: &mut Vec<Node<'t>>) {
    if node.kind() == kind {
        found.push(node);
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        collect(child, kind, found);
    }
}

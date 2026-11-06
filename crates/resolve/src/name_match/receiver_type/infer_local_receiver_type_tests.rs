//! A Swift or Rust receiver's type from its declaration in the function around the call.

use super::infer_local_receiver_type::infer_local_receiver_type;
use crate::test_support::rust_project;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

const FILE: &str = "struct Holder {
    let store = Store()
    func one() -> Bool {
        var heap = TopKHeap()
        return heap.sorted()
    }
    func two(_ p: ProjectType) -> Int { p.count() }
    func three() -> Bool { store.contains(1) }
    func four() {
        let heap = Other()
        heap = TopKHeap()
        heap.sorted()
    }
}
";

fn infer(receiver: &str, line: u32, language: Language) -> Option<String> {
    let ctx = swift_project(&[("Sources/A/H.swift", FILE)]);
    let r = uref(
        "c",
        "x.y",
        EdgeKind::Calls.into(),
        "Sources/A/H.swift",
        language,
        line,
    );
    infer_local_receiver_type(receiver, &r, &ctx)
}

#[test]
fn a_local_or_a_parameter_of_the_calling_function() {
    assert_eq!(
        infer("heap", 5, Language::Swift).as_deref(),
        Some("TopKHeap")
    );
    assert_eq!(
        infer("p", 7, Language::Swift).as_deref(),
        Some("ProjectType")
    );
}

#[test]
fn the_nearest_declaration_above_the_call_wins() {
    assert_eq!(
        infer("heap", 12, Language::Swift).as_deref(),
        Some("TopKHeap")
    );
}

#[test]
fn a_property_outside_the_function_is_not_read_here() {
    assert_eq!(infer("store", 8, Language::Swift), None);
}

#[test]
fn another_language_or_an_unknown_file_answers_nothing() {
    assert_eq!(infer("heap", 5, Language::Kotlin), None);
    let ctx = swift_project(&[("Sources/A/H.swift", FILE)]);
    let r = uref(
        "c",
        "x.y",
        EdgeKind::Calls.into(),
        "Sources/A/Gone.swift",
        Language::Swift,
        5,
    );
    assert_eq!(infer_local_receiver_type("heap", &r, &ctx), None);
}

/// Rust declarations: a constructed local (line 7), a `&mut` annotation (line 11), a typed parameter (line 14), and
/// a function (lines 17-19) that uses a local of another function. The constructed local is written `let heap= ...`
/// with no space before `=`: fork name-matcher.ts:20264 matches an unannotated binding only in that spelling.
const RUST: &str = "pub struct TopKHeap;
pub struct ProjectType;
impl TopKHeap {
    pub fn new() -> Self { TopKHeap }
}
pub fn built() -> usize {
    let heap= TopKHeap::new();
    heap.len()
}
pub fn annotated() -> usize {
    let heap: &mut TopKHeap = other();
    heap.len()
}
pub fn parameter(p: &ProjectType) -> usize {
    p.len()
}
pub fn elsewhere() -> usize {
    heap.len()
}
";

fn rust_infer(receiver: &str, line: u32) -> Option<String> {
    let ctx = rust_project(&[("src/lib.rs", RUST)]);
    let r = uref(
        "c",
        "x.y",
        EdgeKind::Calls.into(),
        "src/lib.rs",
        Language::Rust,
        line,
    );
    infer_local_receiver_type(receiver, &r, &ctx)
}

#[test]
fn u3_rust_a_constructed_local_gives_its_type() {
    // fork name-matcher.ts:20264: `let heap= TopKHeap::new()`, the spelling the unannotated pattern reads.
    assert_eq!(rust_infer("heap", 8).as_deref(), Some("TopKHeap"));
}

/// The constructed local written with a space before `=`, as `let heap = TopKHeap::new();`.
const SPACED: &str = "pub struct TopKHeap;
impl TopKHeap {
    pub fn new() -> Self { TopKHeap }
}
pub fn spaced() -> usize {
    let heap = TopKHeap::new();
    heap.len()
}
";

#[test]
fn u3_rust_a_constructed_local_written_with_a_space_before_equals_gives_no_type() {
    // Control, fork name-matcher.ts:20264: the unannotated pattern has no `\s*` before `=`, so this spelling is no
    // evidence for the shared inferrer. The whole resolver may still resolve the call through U2's reader; only the
    // inferrer's answer is asserted here.
    let ctx = rust_project(&[("src/lib.rs", SPACED)]);
    let r = uref(
        "c",
        "x.y",
        EdgeKind::Calls.into(),
        "src/lib.rs",
        Language::Rust,
        7,
    );
    assert_eq!(infer_local_receiver_type("heap", &r, &ctx), None);
}

#[test]
fn u3_rust_a_reference_annotation_gives_its_type() {
    // fork name-matcher.ts:20268: `heap: &mut TopKHeap`, the annotation of a binding whose value is no type.
    assert_eq!(rust_infer("heap", 12).as_deref(), Some("TopKHeap"));
}

#[test]
fn u3_rust_a_typed_parameter_gives_its_type() {
    // fork name-matcher.ts:20268: `p: &ProjectType`, a parameter of the calling function.
    assert_eq!(rust_infer("p", 15).as_deref(), Some("ProjectType"));
}

#[test]
fn u3_rust_a_declaration_in_another_function_is_not_read() {
    // Control: a local of `built` cannot type `heap` in `elsewhere`; the scan is bounded to the enclosing function.
    assert_eq!(rust_infer("heap", 18), None);
}

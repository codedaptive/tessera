//! Test-only COBOL extraction and syntax access. The three programs' expected answers are the fork's
//! (4fdda779 `extractFromSource`), quoted in the tests that use them.

use super::CobolExtractor;
use ::extract_base::tree_sitter::{extract_tree_sitter, LanguageExtractor};
use ::shared::{EdgeKind, ExtractionResult, Node, NodeKind, ReferenceKind};

/// Data items, a COPY and a sectioned PROCEDURE DIVISION.
pub const PROGRAM: &str = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. TESTPROG.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01  WS-TOTALS.\n           05  WS-COUNT            PIC 9(4) VALUE ZERO.\n           88  WS-DONE             VALUE 'Y'.\n       77  WS-FLAG                 PIC X.\n       COPY CVACT01Y.\n       PROCEDURE DIVISION.\n       MAIN-SECTION SECTION.\n       0000-MAIN.\n           PERFORM 1000-INIT\n           CALL 'CBACT01C' USING WS-TOTALS\n           MOVE WS-A(1) TO WS-B OF WS-C\n           GO TO 9999-END\n           .\n       9999-END.\n           GOBACK.\n";

/// A quoted PROGRAM-ID, FILLER, 66 and VALUE items, write statements, PERFORM THRU and CICS options read through
/// a data item.
pub const WRITES: &str = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. 'QPROG'.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       COPY 'QBOOK' OF MYLIB.\n       01  WS-A.\n           05  FILLER PIC X.\n               88  WS-F VALUE 'Y'.\n           05  WS-B PIC X.\n       66  WS-R RENAMES WS-B.\n       01  WS-T PIC X(4) VALUE 'AB01'.\n       PROCEDURE DIVISION.\n       P1.\n           ADD 1 TO WS-A GIVING WS-B\n           SUBTRACT 1 FROM WS-A GIVING WS-C\n           SUBTRACT 1 FROM WS-D\n           COMPUTE WS-E(2) = 1\n           PERFORM P2 THRU P3\n           CALL WS-T\n           EXEC CICS START TRANSID(WS-T) END-EXEC\n           EXEC CICS LINK PROGRAM(WS-T) END-EXEC\n           IF WS-A = 1 MOVE 2 TO WS-G END-IF\n           MOVE 1 TO EIBRESP SQLCODE WS-H\n           .\n       P2. EXIT.\n       P3. EXIT.\n";

/// CICS options through data items (one of two same-named items with a VALUE), literals of each quote, an
/// over-long TRANSID and a multi-line SQL include.
pub const CICS: &str = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       DATA DIVISION.\n       WORKING-STORAGE SECTION.\n       01  WS-ID PIC X(04).\n       01  WS-ID PIC X(04) VALUE 'ZZ01'.\n       01  WS-NEXT PIC X(04) VALUE 'NX01'.\n       PROCEDURE DIVISION.\n       P1.\n           EXEC CICS RETURN TRANSID(ws-id) END-EXEC\n           EXEC CICS RETURN TRANSID(ws-next) END-EXEC\n           EXEC CICS XCTL PROGRAM(\"PRG#1\") END-EXEC\n           EXEC CICS START TRANSID('ab') END-EXEC\n           EXEC CICS START TRANSID('ABCDE') END-EXEC\n           EXEC SQL\n               INCLUDE   MEMB1\n           END-EXEC\n           .\n";

pub fn run(path: &str, source: &str) -> ExtractionResult {
    extract_tree_sitter(path, source, &CobolExtractor)
}

/// Every symbol after the file node: kind, name, start and end line.
pub fn symbols(result: &ExtractionResult) -> Vec<(NodeKind, &str, u32, u32)> {
    result.nodes.iter().skip(1).map(|n| (n.kind, n.name.as_str(), n.start_line, n.end_line)).collect()
}

pub fn named<'a>(result: &'a ExtractionResult, name: &str) -> &'a Node {
    result.nodes.iter().find(|n| n.name == name).unwrap_or_else(|| panic!("missing {name}: {:?}", result.nodes))
}

/// Each `kind` reference: name, line, column and the name of the node it comes from.
pub fn refs(result: &ExtractionResult, kind: EdgeKind) -> Vec<(&str, u32, u32, &str)> {
    let from_name = |id: &str| result.nodes.iter().find(|n| n.id == id).map_or("?", |n| n.name.as_str());
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| (r.reference_name.as_str(), r.line, r.column, from_name(&r.from_node_id)))
        .collect()
}

/// Each `contains` edge as (parent name, child name).
pub fn containment(result: &ExtractionResult) -> Vec<(&str, &str)> {
    let name = |id: &str| result.nodes.iter().find(|n| n.id == id).map_or("?", |n| n.name.as_str());
    result.edges.iter().filter(|e| e.kind == EdgeKind::Contains).map(|e| (name(&e.source), name(&e.target))).collect()
}

/// Parses fixed-format `source` and hands `f` the first node of `kind` in pre-order.
pub fn with_first<T>(source: &str, kind: &str, f: impl FnOnce(::tree_sitter::Node) -> T) -> T {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&CobolExtractor.grammar()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        if node.kind() == kind {
            return f(node);
        }
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            assert!(cursor.goto_parent(), "no {kind} in {source}");
        }
    }
}

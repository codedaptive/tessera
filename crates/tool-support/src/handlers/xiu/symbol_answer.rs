//! `SymbolAnswer`: one symbol of Xiu's A1 answer.

/// One symbol as A1 answers it: its id, name, kind, file and indexed lines, the byte span of its text on disk, the
/// file's disk hash, and its source. A symbol on a stale file is caught up first; only when that catch-up misses the
/// call's time bound does the answer carry `stale: true` and the disk hash, and no `source` (server spec rule 36).
/// Such an answer also leaves out `start_byte` and `end_byte`: that is the tools lane's reading, pending the designer,
/// since the indexed lines no longer locate the text on disk.
#[derive(Debug, Clone, PartialEq)]
pub struct SymbolAnswer {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub file: String,
    pub start_line: u32,
    pub end_line: u32,
    pub start_byte: Option<usize>,
    pub end_byte: Option<usize>,
    pub hash: String,
    pub stale: bool,
    pub source: Option<String>,
}

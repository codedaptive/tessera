//! `name_segment_vocab_table`: the `name_segment_vocab` table.

use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

/// One row per (word segment, symbol name): each segment `split_identifier_segments` gives for a segmentable node's
/// name, so a prose word finds the names it is part of. The primary key `(segment, name)` keeps a pair once and
/// serves the lookup by segment. It is the fork's table (schema.sql:159) without `WITHOUT ROWID`, which a Kit
/// declaration cannot express, and the Kit is used unchanged; the columns and the key are the same.
pub(super) fn name_segment_vocab_table() -> TableDeclaration {
    TableDeclaration::new(
        "name_segment_vocab",
        vec![Col::text("segment"), Col::text("name")],
        vec!["segment".into(), "name".into()],
    )
}

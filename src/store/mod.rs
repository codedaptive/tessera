//! Store: CodeGraph's SQLite index as data and pure code. It holds the schema text and its version, the ordered
//! migrations, the tails failed references are parked under, and the mapping between `crate::shared` types and
//! column values. Nothing here opens a database. Owned by the store lane.

pub mod reference_tail;
pub mod row;
pub mod schema;

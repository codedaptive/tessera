//! Integration tests of the tools over a real index: `StoreGraph` reads, in a temp folder, what the store's writer
//! wrote, and every read and graph algorithm gives what `InMemoryGraph` gives for the same rows (`store_parity`);
//! a callers traversal over a few thousand nodes is timed (`store_timing`). Search's FTS5 port is checked against a
//! real FTS5 table built as the fork builds `nodes_fts` (`search_fts5_oracle`). The search sidecar is written and read
//! over real files (`search_sidecar`).

mod fts5_oracle_corpus;
mod fts5_oracle_table;
mod index;
mod index_path;
mod project;
mod search_fts5_oracle;
mod search_sidecar;
mod store_parity;
mod store_timing;

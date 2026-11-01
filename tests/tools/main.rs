//! Integration tests of the tools over a real index: `StoreGraph` reads, in a temp folder, what the store's writer
//! wrote, and every read and graph algorithm gives what `InMemoryGraph` gives for the same rows (`store_parity`);
//! a callers traversal over a few thousand nodes is timed (`store_timing`). Search's FTS5 port is checked against a
//! real FTS5 table built as the fork builds `nodes_fts` (`search_fts5_oracle`). The search sidecar is written and read
//! over real files (`search_sidecar`). `search_nodes` runs over a real index and sidecar (`search_rank`), and its
//! FTS and LIKE candidates are checked against SQLite's own (`search_rank_oracle`). `codegraph_status` and
//! `codegraph_files` answer through the server's `Tool` over a repository `index_repo` indexed
//! (`tool_status_files`), and so do `codegraph_search`, `codegraph_callers`, `codegraph_callees` and
//! `codegraph_impact` (`tool_nav`) and `codegraph_node` (`tool_node`), over `indexed_repo`.

mod fts5_oracle_corpus;
mod fts5_oracle_table;
mod index;
mod index_path;
mod indexed_repo;
mod project;
mod search_fts5_oracle;
mod search_index;
mod search_rank;
mod search_rank_oracle;
mod search_rank_timing;
mod search_sidecar;
mod store_parity;
mod store_timing;
mod tool_nav;
mod tool_nav_rework;
mod tool_node;
mod tool_status_files;

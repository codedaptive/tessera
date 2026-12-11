//! Integration tests of the store over a real file: writing, reopening and reading through a second connection
//! (`round_trip`); what the store relies on in PersistenceKit, so a Kit update cannot change it silently
//! (`kit_contract`); recovery from a failed `COMMIT` (`failed_commit`); the reads the tools and resolve lanes use
//! (`tools_reads`); the node catalog and revision a search sidecar uses (`search_reads`); the writes a sync makes
//! (`sync_writes`); flags written as `None` (`unknown_flags`); the WAL heal a writer open runs and a reader
//! open does not (`wal_heal`); a new index's pending BM25 counts (`cold_build_counts`); the declared node row id
//! across migration and later writes (`row_id_migration`); failed-reference index migration (`failed_reference_layout`);
//! the indexes selected for store reads (`index_plans`); an index's write count, incomplete mark and one-state reads
//! (`index_state`); the sub-project scan in a named data folder (`find_indexed_subproject_roots_in`); and committed
//! rows and the incomplete mark after a cold build exits without closing (`cold_build_crash`).

mod cold_build_counts;
mod cold_build_crash;
mod explore_reads;
mod failed_commit;
mod failed_reference_layout;
mod find_indexed_subproject_roots_in;
mod index_folder_git_status;
mod index_plans;
mod index_state;
mod kit_contract;
mod name_substring_index;
mod reader_lock;
mod round_trip;
mod row_id_migration;
mod rows;
mod search_reads;
mod search_terms_rows;
mod search_terms_schema;
mod sync_writes;
mod temp_dir;
mod tools_reads;
mod unknown_flags;
mod v7_file;
mod wal_heal;

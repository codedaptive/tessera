//! A Done 11 owner as the report's Owner column shows it: the lane and the code's file:line.
use std::fmt;

use super::XiuOwner;

impl fmt::Display for XiuOwner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            XiuOwner::Symbol => "tools, crates/tool-symbol/src/handlers/xiu_symbol/answer_symbol.rs:29",
            XiuOwner::Span => {
                "tools, crates/tool-support/src/handlers/xiu/byte_range.rs:9 (byte_range), called from \
                 crates/tool-symbol/src/handlers/xiu_symbol/symbol_answer_of.rs:18"
            }
            XiuOwner::SymbolsIn => "tools, crates/tool-symbol/src/handlers/xiu_symbol/answer_symbols_in.rs:23",
            XiuOwner::Changed => "tools, crates/tool-changed/src/handlers/xiu_changed/answer_changed.rs:23",
            XiuOwner::Reread => {
                "tools, crates/tool-changed/src/handlers/xiu_changed/answer_changed.rs:23; sync, the builder's \
                 re-read: crates/builder-process/src/builder_process/builder_client_sync_paths.rs:14 \
                 (BuilderClient::sync_paths)"
            }
            XiuOwner::Registry => "registry crates/cli/src/registry/tool_registry.rs:127-151 (orchestrator)",
            XiuOwner::ParseCheck => {
                "extract crates/extract/src/parse_check/parse_check.rs:22; tools (no tool); registry \
                 crates/cli/src/registry/tool_registry.rs:127-151 (orchestrator)"
            }
            XiuOwner::NoCode => {
                "tools (no handler); registry crates/cli/src/registry/tool_registry.rs:127-151 (orchestrator)"
            }
            XiuOwner::Cli => {
                "crates/cli: crates/cli/src/registry/tool_registry.rs:152-159 (CLI commands registered) and \
                 crates/cli/src/run.rs:106 (dispatch_command answers `unknown command`)"
            }
            XiuOwner::Writes => {
                "tools, the read call the answer names (handlers registered at \
                 crates/cli/src/registry/tool_registry.rs:127-151); sync if a builder write"
            }
            XiuOwner::IndexWrites => {
                "sync (crates/index/src/engine/sync_repo_tests.rs:180 rit_an_unchanged_tree_does_no_work; the first \
                 served call on an unedited, current project)"
            }
            XiuOwner::Nobody => "",
        })
    }
}

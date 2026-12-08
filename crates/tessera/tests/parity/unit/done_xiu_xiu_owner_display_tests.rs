use crate::done::xiu::XiuOwner::{self, *};

#[test]
fn zut_xiu_owner_display() {
    let rows: [(XiuOwner, &str); 12] = [
        (Symbol, "tools, crates/tool-symbol/src/handlers/xiu_symbol/answer_symbol.rs:29"),
        (
            Span,
            "tools, crates/tool-support/src/handlers/xiu/byte_range.rs:9 (byte_range), called from \
             crates/tool-symbol/src/handlers/xiu_symbol/symbol_answer_of.rs:18",
        ),
        (SymbolsIn, "tools, crates/tool-symbol/src/handlers/xiu_symbol/answer_symbols_in.rs:23"),
        (Changed, "tools, crates/tool-changed/src/handlers/xiu_changed/answer_changed.rs:23"),
        (
            Reread,
            "tools, crates/tool-changed/src/handlers/xiu_changed/answer_changed.rs:23; sync, the builder's re-read: \
             crates/builder-process/src/builder_process/builder_client_sync_paths.rs:14 (BuilderClient::sync_paths)",
        ),
        (Registry, "registry crates/cli/src/registry/tool_registry.rs:127-151 (orchestrator)"),
        (
            ParseCheck,
            "extract crates/extract/src/parse_check/parse_check.rs:22; tools (no tool); registry \
             crates/cli/src/registry/tool_registry.rs:127-151 (orchestrator)",
        ),
        (NoCode, "tools (no handler); registry crates/cli/src/registry/tool_registry.rs:127-151 (orchestrator)"),
        (
            Cli,
            "crates/cli: crates/cli/src/registry/tool_registry.rs:152-159 (CLI commands registered) and \
             crates/cli/src/run.rs:106 (dispatch_command answers `unknown command`)",
        ),
        (
            Writes,
            "tools, the read call the answer names (handlers registered at \
             crates/cli/src/registry/tool_registry.rs:127-151); sync if a builder write",
        ),
        (
            IndexWrites,
            "sync (crates/index/src/engine/sync_repo_tests.rs:180 rit_an_unchanged_tree_does_no_work; the first served \
             call on an unedited, current project)",
        ),
        (Nobody, ""),
    ];
    for (owner, want) in rows {
        assert_eq!(owner.to_string(), want, "{owner:?}");
    }
}

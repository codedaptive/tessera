//! The fork's rebuild warning (`codegraph.ts:393-398`): written on stderr only while another live process holds
//! the rebuild lock, its glyph alone painted.
#![cfg(unix)]

use super::warn_rebuild_in_progress;
use ::cli_support::{Glyphs, ANSI_COLORS, UNICODE_GLYPHS};
use ::host_lock::writer::{writer_pid_path, REBUILD_LOCK_FILE};
use ::shared::test_support::TempDir;
use ::shared::PROGRAM_NAME;

mod integration {
    use super::*;

    #[test]
    fn zit_the_rebuild_warning_is_written_only_while_another_process_rebuilds() {
        let painted = Glyphs { colors: ANSI_COLORS, ..UNICODE_GLYPHS };
        let rows: [(&str, bool, &Glyphs, String); 3] = [
            ("no lock", false, &UNICODE_GLYPHS, String::new()),
            ("rebuild lock, plain", true, &UNICODE_GLYPHS, format!("⚠ An index rebuild (\"{PROGRAM_NAME} index\") is running in another process — this answer comes from the part of the index it has rebuilt so far.\n")),
            ("rebuild lock, color", true, &painted, format!("\x1b[33m⚠\x1b[0m An index rebuild (\"{PROGRAM_NAME} index\") is running in another process — this answer comes from the part of the index it has rebuilt so far.\n")),
        ];
        for (name, locked, glyphs, expected) in rows {
            let tmp = TempDir::new("nav-warn-rebuild");
            if locked {
                let lock = writer_pid_path(&tmp.path, REBUILD_LOCK_FILE);
                std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
                // The test runner's parent: alive, and not this process (a lock of its own is not "another process").
                let pid = std::os::unix::process::parent_id();
                std::fs::write(&lock, serde_json::json!({"pid": pid, "mode": "rebuild"}).to_string()).unwrap();
            }
            let mut err = Vec::new();
            warn_rebuild_in_progress(&tmp.path, glyphs, &mut err).unwrap();
            assert_eq!(String::from_utf8(err).unwrap(), expected, "{name}");
        }
    }
}

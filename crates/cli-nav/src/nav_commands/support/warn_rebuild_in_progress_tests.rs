//! The rebuild warning (`codegraph.ts:393-398`): written on stderr only while another live process holds the
//! rebuild lock in the data folder asked about, its glyph alone painted.
#![cfg(unix)]

use super::warn_rebuild_in_progress;
use ::cli_support::{Glyphs, ANSI_COLORS, UNICODE_GLYPHS};
use ::shared::test_support::TempDir;

const PLAIN: &str = "⚠ An index rebuild (";
const PAINTED: &str = "\x1b[33m⚠\x1b[0m An index rebuild (";
const TAIL: &str = " index\") is running in another process — this answer comes from the part of the index it has rebuilt so far.\n";

mod integration {
    use super::*;

    #[test]
    fn zit_the_rebuild_warning_reads_the_lock_in_the_folder_asked_about() {
        let painted = Glyphs { colors: ANSI_COLORS, ..UNICODE_GLYPHS };
        // (case, folder holding pid 1's rebuild lock, folder asked about, glyphs, the line's start: None for no line)
        let rows: [(&str, Option<&str>, Option<&str>, &Glyphs, Option<&str>); 7] = [
            ("custom held, custom asked", Some(".custom"), Some(".custom"), &UNICODE_GLYPHS, Some(PLAIN)),
            ("custom held, custom asked, color", Some(".custom"), Some(".custom"), &painted, Some(PAINTED)),
            ("custom held, default asked", Some(".custom"), None, &UNICODE_GLYPHS, None),
            ("default held, default asked", Some(::store::location::DEFAULT_CODEGRAPH_DIR), None, &UNICODE_GLYPHS, Some(PLAIN)),
            ("default held, custom asked", Some(::store::location::DEFAULT_CODEGRAPH_DIR), Some(".custom"), &UNICODE_GLYPHS, None),
            ("no lock, default asked", None, None, &UNICODE_GLYPHS, None),
            ("no lock, custom asked", None, Some(".custom"), &UNICODE_GLYPHS, None),
        ];
        for (case, held_in, asked, glyphs, start) in rows {
            let tmp = TempDir::new("nav-warn-rebuild");
            if let Some(dir) = held_in {
                std::fs::create_dir_all(tmp.path.join(dir)).unwrap();
                // pid 1 is alive and never this process, so the lock is another process's.
                std::fs::write(tmp.path.join(dir).join("rebuild.pid"), r#"{"pid":1,"mode":"rebuild"}"#).unwrap();
            }
            let mut err = Vec::new();
            warn_rebuild_in_progress(&tmp.path, asked, glyphs, &mut err).unwrap();
            let written = String::from_utf8(err).unwrap();
            match start {
                None => assert_eq!(written, "", "{case}"),
                Some(start) => assert!(written.starts_with(start) && written.ends_with(TAIL), "{case}: {written:?}"),
            }
        }
    }
}

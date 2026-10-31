//! `open_hint`: what to check, for the failures an open meets in practice (the fork's `HINTS` in
//! `src/db/open-error.ts`).

/// The fork's hint for the code SQLite names `sqlite_code`, or `None` for a code it has none for.
pub(super) fn open_hint(sqlite_code: &str) -> Option<&'static str> {
    let hint = match sqlite_code {
        "SQLITE_BUSY" => "Another process has the database locked; retry when it is done.",
        "SQLITE_PERM" => "Check that you can read and write the file and its folder.",
        "SQLITE_READONLY" => {
            "The database or its folder is read-only, and CodeGraph has to write its index there."
        }
        "SQLITE_IOERR" => {
            "SQLite could not read or write the file. On a network share, or another filesystem without reliable \
             file locking, keep the project and its index on a local disk."
        }
        "SQLITE_CORRUPT" => "The database is damaged; run \"codegraph index\" to rebuild it.",
        "SQLITE_FULL" => "The disk is full.",
        "SQLITE_CANTOPEN" => {
            "Check that the folder exists and that you can read and write it, and that no other program (a backup \
             or antivirus scan, say) holds the file open."
        }
        "SQLITE_NOTADB" => {
            "The file is not a SQLite database; move it aside and run \"codegraph init\" to build a new index."
        }
        _ => return None,
    };
    Some(hint)
}
